# Crop the chosen candidate for each slot to art/<slot>.jpg and rewrite CREDITS.md.
# PICKS: slot -> (candidate index, focus x 0..1, focus y 0..1, zoom >= 1[, source slot in tools/raw])
import json, os, sys
from PIL import Image

W, H = 400, 300
PICKS = {
    'c_dozer': (1, .5, .5, 1, 'c_dozer2'), 'c_chinook': (3, .5, .5, 1.25), 'c_ranger': (0, .74, .36, 1.4, 'c_ranger2'), 'c_javelin': (4, .55, .5, 1),
    'c_humvee': (2, .4, .5, 1.1), 'c_avenger': (4, .5, .5, 1), 'c_bradley': (1, .55, .6, 1.3), 'c_abrams': (0, .6, .55, 1.15),
    'c_paladin': (0, .4, .6, 1.2), 'c_himars': (0, .4, .5, 1), 'c_apache': (4, .5, .5, 1), 'c_raptor': (4, .5, .5, 1), 'c_reaper': (1, .45, .5, 1),
    'm_dozer': (2, .55, .55, 1.3), 'm_truck': (1, .45, .55, 1.1, 'm_truck2'), 'm_conscript': (0, .4, .4, 1), 'm_kornet': (3, .5, .5, 1.2),
    'm_btr': (0, .5, .6, 1.1), 'm_tunguska': (0, .45, .55, 1), 'm_t90': (0, .5, .75, 1.7), 'm_msta': (4, .5, .5, 1),
    'm_armata': (0, .5, .55, 1), 'm_smerch': (2, .45, .55, 1.1), 'm_hind': (1, .5, .5, 1.15), 'm_flanker': (0, .5, .5, 1.3),
    'a_pickup': (3, .5, .5, 1.05, 'a_pickup2'), 'a_worker': (3, .62, .6, 1.25, 'b_barracks'), 'a_militia': (1, .5, .4, 1), 'a_rpg': (0, .45, .5, 1.2), 'a_technical': (1, .5, .5, 1),
    'a_flak': (0, .5, .45, 1), 'a_t55': (1, .5, .55, 1.1), 'a_grad': (0, .5, .5, 1), 'a_scud': (3, .5, .5, 1), 'a_fpv': (0, .55, .5, 1), 'a_shahed': (4, .3, .45, 1.1, 'a_shahed4'),
    'b_hq': (2, .5, .45, 1.2), 'b_power': (4, .45, .4, 1.3), 'b_factory': (2, .5, .5, 1), 'b_airfield': (1, .45, .55, 1.15), 'b_tech': (1, .5, .5, 1.1),
    'b_turret': (0, .5, .5, 1), 'b_depot': (1, .55, .5, 1, 'b_depot4'), 'b_barracks': (1, .5, .5, 1, 'b_barracks4'), 'b_aa': (4, .55, .45, 1), 'b_derrick': (2, .45, .45, 1.15),
    'p_recon': (2, .5, .5, 1), 'p_strike': (0, .45, .55, 1.15), 'p_carpet': (1, .5, .5, 1), 'p_airdrop': (1, .55, .5, 1), 'p_dronestrike': (3, .5, .5, 1),
    'p_repair': (2, .5, .5, 1), 'p_barrage': (3, .5, .5, 1), 'p_firestorm': (0, .5, .55, 1.1),
    'p_gunships': (1, .5, .4, 1.2), 'p_ambush': (3, .5, .5, 1), 'p_blackout': (2, .5, .5, 1), 'p_swarm': (2, .5, .5, 1.6), 'p_scudstrike': (0, .55, .45, 1), 'p_reserve': (0, .45, .6, 1.2, 'p_reserve4'), 'p_convoy': (3, .55, .5, 1.15, 'a_technical'),
'c_engineer': (0, .5, .5, 1), 'c_guardian': (2, .55, .6, 1.1), 'c_jammer': (0, .5, .6, 1.1), 'c_gunship': (0, .43, .3, 1.8),
'c_cargo': (4, .5, .5, 1), 'm_hacker': (0, .45, .5, 1), 'm_command': (1, .5, .5, 1), 'm_brem': (2, .5, .55, 1.1),
'm_tos': (0, .5, .55, 1.2),
'm_j20': (1, .4, .5, 1), 'a_mortar': (2, .5, .5, 1), 'a_saboteur': (0, .5, .5, 1),
'a_quad': (1, .5, .55, 1), 'a_breacher': (2, .5, .55, 1.1), 'b_relay': (1, .5, .45, 1.1), 'b_fb_tow': (0, .4, .4, 1),
'b_fb_radar': (0, .45, .5, 1), 'b_heavy': (2, .55, .7, 1.6), 'b_cyber': (2, .5, .55, 1), 'b_pillbox': (0, .2, .7, 1.7),
'b_tunnel': (1, .5, .5, 1), 'b_market': (2, .5, .6, 1.1), 'c_cca': (0, .5, .5, 1), 'p_ewjam': (0, .62, .82, 2.4),
'p_scraprun': (2, .5, .6, 1), 'b_ied': (1, .5, .5, 1), 'p_dongfeng': (0, .42, .55, 1.15),
'c_f35': (0, .5, .52, 1),
'c_medic': (6, .35, .5, 1.25), 'c_sniper': (1, .5, .5, 1), 'c_leonidas': (5, .27, .42, 1.35), 'c_switch': (1, .5, .5, 1.1),
'c_valor': (13, .5, .5, 1, 'c_valor3'), 'c_altius': (0, .45, .5, 1), 'm_phl': (0, .5, .5, 1), 'm_medic': (2, .55, .45, 1.3),
'm_sniper': (0, .4, .45, 1), 'm_wingloong': (1, .5, .6, 1.9), 'm_wolf': (0, .45, .5, 1), 'm_hive': (1, .5, .45, 1),
'm_micro': (1, .2, .42, 2), 'a_sapper': (13, .5, .45, 1), 'a_medic': (5, .5, .5, 1), 'a_sniper': (7, .45, .5, 1),
'a_vbied': (19, .6, .5, 1), 'a_van': (1, .5, .5, 1), 'a_wave': (6, .5, .5, 1), 'b_dropzone': (2, .5, .5, 1),
'b_fb_cram': (6, .5, .5, 1), 'b_super': (22, .5, .5, 1), 'b_intel': (0, .5, .5, 1), 'b_bunker': (16, .5, .5, 1),
'b_tower': (8, .4, .5, 1), 'b_traps': (0, .5, .55, 1), 'b_mine': (2, .5, .5, 1), 'b_sandbag': (21, .5, .5, 1),
'b_wire': (2, .5, .5, 1), 'b_mgnest': (7, .5, .55, 1), 'b_wolfbay': (17, .5, .55, 1), 'b_decoy': (4, .5, .5, 1),
'b_civ': (28, .36, .8, 1.75), 'b_navalyard': (0, .4, .55, 1), 'b_bonus_cache': (5, .5, .55, 1, 'b_dropzone'), 'b_bonus_hospital': (7, .5, .6, 1.3),
'b_bonus_radar': (5, .5, .5, 1), 'b_bonus_armory': (4, .5, .5, 1), 'b_bonus_uplink': (5, .5, .5, 1), 'p_tomahawk': (5, .5, .45, 1),
'p_airlift': (5, .5, .5, 1), 'p_levy': (0, .5, .45, 1, 'p_levy3'), 'p_heist': (20, .5, .55, 1.1, 'p_heist3'), 'p_mortars': (5, .4, .5, 1),
'p_decoys': (1, .5, .5, 1, 'b_decoy'), 'p_mop': (4, .45, .5, 1), 'p_hgv': (7, .55, .5, 1, 'm_parade'), 'p_shahedwave': (11, .22, .38, 1.7, 'a_wave'),
'p_harm': (1, .55, .5, 1), 'p_decoysalvo': (9, .5, .5, 1), 'p_terror': (11, .5, .5, 1), 'c_mkvi': (1, .5, .55, 1.15),
'c_burke': (7, .5, .6, 1.1), 'c_virginia': (9, .45, .55, 1), 'c_zumwalt': (2, .6, .55, 1.15), 'm_militia': (2, .45, .4, 1.1),
'm_houbei': (0, .5, .55, 1.2), 'm_renhai': (9, .55, .5, 1), 'm_buyan': (6, .5, .5, 1), 'a_skiff': (17, .5, .55, 1.3, 'a_skiff2'),
'a_flakdhow': (2, .5, .5, 1), 'a_dboat': (1, .5, .6, 1), 'a_rocketdhow': (11, .5, .55, 1, 'a_flakdhow'),
'r_t90m': (0, 0.5, 0.5, 1.0),
'r_t72': (0, 0.47, 0.55, 1.8),
'r_su34': (0, 0.55, 0.5, 1.0),
'r_ka52': (0, 0.5, 0.45, 1.1),
'r_su57': (0, 0.84, 0.42, 2.2),
'r_pantsir': (0, 0.45, 0.45, 1.0),
'r_tos': (0, 0.5, 0.67, 2.4),
'r_msta': (0, 0.5, 0.6, 1.6),
'r_t14': (0, 0.55, 0.55, 1.0),
'r_bmp3': (0, 0.45, 0.6, 1.3),
'r_btr': (0, 0.42, 0.62, 1.5),
'r_kamaz': (0, 0.53, 0.45, 1.45),
'b_challenger': (0, 0.6, 0.58, 1.3),
'b_warrior': (0, 0.6, 0.55, 1.35),
'b_man': (0, 0.6, 0.5, 1.4),
'b_jackal': (0, 0.55, 0.5, 1.1),
'b_stormer': (0, 0.52, 0.55, 1.7),
'b_wildcat': (0, 0.55, 0.5, 1.45),
'b_apache': (0, 0.5, 0.5, 1.0),
'b_mlrs': (0, 0.42, 0.55, 1.1),
'b_type45': (0, 0.68, 0.52, 1.7),
'b_type26': (0, 0.58, 0.55, 1.05),
'b_f35b': (0, 0.45, 0.5, 1.0),
'b_astute': (0, 0.6, 0.56, 2.0),
'k_pokpung': (0, 0.6, 0.84, 2.0),
'k_koksan': (0, 0.5, 0.6, 1.0),
'k_rifle': (0, 0.62, 0.45, 1.25),
'k_hwasong': (0, 0.6, 0.45, 1.35),
'k_saetbyol': (0, 0.55, 0.72, 1.12),
'k_an2': (0, 0.5, 0.5, 1.0),
'k_mig29': (0, 0.77, 0.44, 2.6),
'k_rpg': (0, 0.62, 0.48, 1.6),
'k_mortar': (0, 0.5, 0.45, 1.0),
'k_sniper': (0, 0.42, 0.5, 1.1),
'r_tigr': (0, 0.45, 0.6, 1.6),
'r_imr': (0, 0.62, 0.47, 1.5),
'r_tornado': (0, 0.5, 0.45, 1.0),
'r_krasukha': (0, 0.55, 0.5, 1.0),
'r_orlan': (0, 0.45, 0.45, 1.0),
'r_lancet': (0, 0.45, 0.55, 1.2),
'r_geran': (0, 0.38, 0.55, 1.35),
'r_gorshkov': (0, 0.63, 0.66, 1.55),
'r_buyan': (0, 0.52, 0.55, 1.2),
'r_kilo': (0, 0.55, 0.55, 1.1),
'r_raptor': (0, 0.47, 0.57, 1.45),
'c_lcac': (0, 0.6, 0.5, 1.0),
'a_barge': (0, 0.55, 0.6, 1.15),
'r_kornet': (0, 0.35, 0.45, 1.15),
'r_sniper': (0, 0.5, 0.5, 1.0),
'r_spetsnaz': (0, 0.5, 0.45, 1.0),
'b_nlaw': (0, 0.45, 0.6, 1.25),
'b_rifle': (0, 0.4, 0.45, 1.0),
'b_typhoon': (0, 0.5, 0.47, 1.15),
'b_archer': (0, 0.42, 0.55, 1.2),
'b_dragonfire': (0, 0.6, 0.4, 1.0),
'b_sniper': (0, 0.45, 0.5, 1.1),
'b_sas': (0, 0.6, 0.62, 1.3),
'b_protector': (0, 0.45, 0.32, 1.3),
'b_p2000': (0, 0.72, 0.58, 2.6),
'b_lcu': (0, 0.55, 0.5, 1.05),
'b_sapper': (0, 0.55, 0.45, 1.25),
'b_terrier': (0, 0.5, 0.55, 1.1),
'b_medic': (0, 0.52, 0.55, 1.1),
'k_truck': (0, 0.45, 0.62, 1.45),
'k_storm': (0, 0.5, 0.42, 1.7),
'k_m2010': (0, 0.6, 0.28, 1.3),
'k_spaag': (0, 0.5, 0.55, 1.15),
'k_chonma': (0, 0.5, 0.52, 1.1),
'k_bulsae': (0, 0.5, 0.5, 1.05),
'k_kn25': (0, 0.62, 0.55, 1.35),
'k_kamikaze': (0, 0.5, 0.5, 1.0),
'k_sango': (0, 0.62, 0.62, 1.6),
'k_nongo': (0, 0.5, 0.5, 1.0),
'k_choe': (0, 0.5, 0.55, 1.0),
'k_chaho': (0, 0.4, 0.55, 1.1),
'k_kongbang': (0, 0.6, 0.38, 1.5),
'k_medic': (0, 0.55, 0.5, 1.1),
'r_dyugon': (0, 0.55, 0.6, 1.05),
'r_motor': (0, 0.45, 0.45, 1.0),
'r_shturm': (0, 0.5, 0.5, 1.0),
'b_navalyard_meridian': (0, 0.5, 0.43, 1.9),
'b_navalyard_ashfall': (0, 0.55, 0.5, 1.1),
'b_navalyard_uk': (0, 0.66, 0.58, 1.25),
'b_navalyard_russia': (0, 0.47, 0.5, 1.2),
'b_navalyard_korea': (0, 0.47, 0.55, 1.1),
'b_gas': (0, 0.5, 0.45, 1.15),
'b_pit': (0, 0.5, 0.55, 1.0),
'b_uor': (0, 1.0, 0.45, 3.6),
}

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
raw = os.environ.get('PHOTO_RAW') or os.path.join(root, 'tools', 'raw')  # candidate folder; PHOTO_RAW overrides tools/raw
meta = json.load(open(os.path.join(root, 'tools', 'meta.json')))
rows = []
for slot, (n, fx, fy, zoom, *alt) in PICKS.items():
    fn = f'{alt[0] if alt else slot}_{n}.jpg'; src = os.path.join(raw, fn); dst = os.path.join(root, 'art', slot + '.jpg')
    if fn not in meta or not (os.path.exists(src) or os.path.exists(dst)):
        print('missing', fn); continue
    if os.path.exists(src):  # candidate not on disk: keep the portrait already in art/ and still credit it
        im = Image.open(src).convert('RGB'); iw, ih = im.size
        cw = min(iw, ih * W / H) / zoom; ch = cw * H / W
        x0 = min(max(fx * iw - cw / 2, 0), iw - cw); y0 = min(max(fy * ih - ch / 2, 0), ih - ch)
        im.crop((round(x0), round(y0), round(x0 + cw), round(y0 + ch))).resize((W, H), Image.LANCZOS).save(dst, quality=84, optimize=True)
    m = meta[fn]; rows.append((slot, m['title'].replace('File:', ''), m['page'], m['lic'], m['credit']))

keep = {s + '.jpg' for s in PICKS}
for f in os.listdir(os.path.join(root, 'art')):
    if f.endswith('.jpg') and f not in keep: os.remove(os.path.join(root, 'art', f))

esc = lambda s: s.replace('|', '/')
with open(os.path.join(root, 'CREDITS.md'), 'w') as f:
    f.write('# Photo credits\n\nUnit, building and power portraits are cropped from photographs on Wikimedia Commons. '
            'Each is labeled there as public domain or CC BY; the license and credit below are copied from the Commons page and were not independently verified. '
            'Re-check before any public release; `rust/desktop/assets/portraits/PLACEHOLDERS.md` lists the ones we could not confirm.\n\n| Portrait | File on Commons | License | Credit |\n|---|---|---|---|\n')
    for slot, title, page, lic, credit in rows:
        f.write(f'| {slot} | [{esc(title)}]({page}) | {esc(lic)} | {esc(credit)} |\n')
    f.write('\n## Ground and surface textures\n\nTerrain, rock, road and concrete materials in `tex/` are packed from photo-scanned sets published by Poly Haven (polyhaven.com) under CC0. `tools/fetch_textures.py` lists the set ids and rebuilds the files.\n'
            '\n## Map shorelines\n\n- Wake Island (`src/coasts/wake.js`): traced from "Wake Island from ISS" (ISS033-E-7873), NASA Expedition 33 crew, public domain, https://commons.wikimedia.org/wiki/File:Wake_Island_from_ISS.jpg\n')
json.dump([[t, pg, lic, cr] for _, t, pg, lic, cr in rows], open(os.path.join(root, 'art', 'credits.json'), 'w'), ensure_ascii=False, separators=(',', ':'))
print(len(rows), 'portraits written')
