#!/usr/bin/env python3
"""Photographs units and buildings in the running desktop game for their portraits.

  python3 tools/portraits.py <map> <factions> <shot> [<shot> ...]

  <factions>  yours first, as FL_FACTIONS takes them: korea,ashfall or coalition:c_auto,ashfall
  <shot>      <id>@<x>,<z>[:<distance>[:<yaw>[:<tilt>[:<height>[:<crop>]]]]]
              Leave out @<x>,<z> to photograph the same one again from elsewhere.
              yaw     radians round from its nose (0.6)
              tilt    radians the camera looks down (0.12)
              height  metres over its feet to aim at (1.5)
              crop    share of the picture's height kept, from the middle (0.9)

The full pictures and the 400x300 portraits (<n>-<id>.jpg) go to PORTRAIT_OUT (tools/raw/portraits);
copy the ones you want to rust/desktop/assets/portraits/ and list them in PLACEHOLDERS.md there.

The unit appears facing the middle of the map. Its lit side shows best from a place southwest of the
middle (x and z below zero), with a yaw near 0.5 or -0.5 (on Dust Devil the sun is behind that side). A soldier fits at 4 m, a tank at about 15,
a missile launcher at 45. A missing picture, or one with the game's panels in it, means that the unit
did not appear: too many at once for the supply limit, or not one this general can have.
Needs a release build of rust/desktop, Pillow, and on a machine without a screen xvfb-run.
"""
import os, shutil, subprocess, sys
from PIL import Image

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if len(sys.argv) < 4: sys.exit(__doc__)
field, factions, shots = sys.argv[1], sys.argv[2], sys.argv[3:]
out = os.path.abspath(os.environ.get('PORTRAIT_OUT', os.path.join(root, 'tools/raw/portraits')))
os.makedirs(out, exist_ok=True)
for f in os.listdir(out):
    if f[:4].isdigit() and f.endswith('.jpg'): os.remove(os.path.join(out, f))

spawns, cams, ids = [], ['0,0,9,0,.5,0'], []
for s in shots:
    who, *f = s.split(':')
    dist, yaw, tilt, height, crop = f + ['15', '0.6', '0.12', '1.5', '0.9'][len(f):]
    unit = who.split('@')[0]
    if '@' in who: spawns.append('spawn:' + who)
    cams.append(f'{unit},{dist},{yaw},{tilt},{height}'); ids.append((unit, float(crop)))

game = os.path.join(root, 'rust/desktop/target/release/faultline-desktop' + ('.exe' if os.name == 'nt' else ''))
cmd = [game]
if sys.platform == 'linux' and not os.environ.get('DISPLAY') and shutil.which('xvfb-run'):
    cmd = ['xvfb-run', '-a', '-s', '-screen 0 1600x900x24', game]
env = dict(os.environ, FL_PLAY=field, FL_FACTIONS=factions, FL_POWER=';'.join(spawns), FL_CAM=';'.join(cams),
           FL_NOFOG='1', FL_VOLUME='0', FL_STEP='0.05', FL_FILM=f'{out},5,{len(cams)},1')
subprocess.run(cmd, env=env, timeout=600, check=True)

for n, (unit, crop) in enumerate(ids):
    src = os.path.join(out, f'{n:04}.jpg')
    if not os.path.exists(src): print('no picture of', unit); continue
    im = Image.open(src).convert('RGB')
    h = im.height * crop; w = h * 4 / 3
    x, y = (im.width - w) / 2, (im.height - h) / 2
    im.crop((round(x), round(y), round(x + w), round(y + h))).resize((400, 300), Image.LANCZOS).save(os.path.join(out, f'{n}-{unit}.jpg'), quality=90)
    print(os.path.join(out, f'{n}-{unit}.jpg'))
