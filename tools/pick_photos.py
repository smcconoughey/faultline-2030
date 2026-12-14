# Crop the chosen candidate for each slot to art/<slot>.jpg and rewrite CREDITS.md.
# PICKS: slot -> (candidate index, focus x 0..1, focus y 0..1, zoom >= 1)
import json, os, sys
from PIL import Image

W, H = 400, 300
PICKS = {
    'c_dozer': (2, .5, .5, 1), 'c_chinook': (3, .5, .5, 1.25), 'c_ranger': (3, .5, .5, 1), 'c_javelin': (4, .55, .5, 1),
    'c_humvee': (2, .4, .5, 1.1), 'c_avenger': (4, .5, .5, 1), 'c_bradley': (1, .55, .6, 1.3), 'c_abrams': (0, .6, .55, 1.15),
    'c_paladin': (0, .4, .6, 1.2), 'c_himars': (0, .4, .5, 1), 'c_apache': (4, .5, .5, 1), 'c_raptor': (4, .5, .5, 1), 'c_reaper': (1, .45, .5, 1),
    'm_dozer': (2, .55, .55, 1.3), 'm_truck': (0, .7, .4, 1.4), 'm_conscript': (0, .4, .4, 1), 'm_kornet': (3, .5, .5, 1.2),
    'm_btr': (0, .5, .6, 1.1), 'm_tunguska': (0, .45, .55, 1), 'm_t90': (0, .5, .75, 1.7), 'm_msta': (4, .5, .5, 1),
    'm_armata': (0, .5, .55, 1), 'm_smerch': (2, .45, .55, 1.1), 'm_hind': (1, .5, .5, 1.15), 'm_flanker': (0, .5, .5, 1.3),
    'a_pickup': (0, .5, .5, 1), 'a_militia': (1, .5, .4, 1), 'a_rpg': (0, .45, .5, 1.2), 'a_technical': (1, .5, .5, 1),
    'a_flak': (0, .5, .45, 1), 'a_t55': (1, .5, .55, 1.1), 'a_grad': (0, .5, .5, 1), 'a_scud': (3, .5, .5, 1), 'a_fpv': (0, .55, .5, 1),
}

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
meta = json.load(open(os.path.join(root, 'tools', 'meta.json')))
rows = []
for slot, (n, fx, fy, zoom) in PICKS.items():
    fn = f'{slot}_{n}.jpg'; src = os.path.join(root, 'tools', 'raw', fn)
    if not os.path.exists(src) or fn not in meta:
        print('missing', fn); continue
    im = Image.open(src).convert('RGB'); iw, ih = im.size
    cw = min(iw, ih * W / H) / zoom; ch = cw * H / W
    x0 = min(max(fx * iw - cw / 2, 0), iw - cw); y0 = min(max(fy * ih - ch / 2, 0), ih - ch)
    im.crop((round(x0), round(y0), round(x0 + cw), round(y0 + ch))).resize((W, H), Image.LANCZOS).save(os.path.join(root, 'art', slot + '.jpg'), quality=84, optimize=True)
    m = meta[fn]; rows.append((slot, m['title'].replace('File:', ''), m['page'], m['lic'], m['credit']))

keep = {s + '.jpg' for s in PICKS}
for f in os.listdir(os.path.join(root, 'art')):
    if f.endswith('.jpg') and f not in keep: os.remove(os.path.join(root, 'art', f))

esc = lambda s: s.replace('|', '/')
with open(os.path.join(root, 'CREDITS.md'), 'w') as f:
    f.write('# Photo credits\n\nUnit, building and power portraits are cropped from photographs on Wikimedia Commons. '
            'Each is labeled there as public domain or CC BY; the license and credit below are copied from the Commons page and were not independently verified. '
            'Re-check before any public release.\n\n| Portrait | File on Commons | License | Credit |\n|---|---|---|---|\n')
    for slot, title, page, lic, credit in rows:
        f.write(f'| {slot} | [{esc(title)}]({page}) | {esc(lic)} | {esc(credit)} |\n')
print(len(rows), 'portraits written')
