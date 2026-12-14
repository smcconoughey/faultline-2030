# Download CC0 PBR textures from Poly Haven and pack each into two JPGs under tex/:
#   <id>_a.jpg  albedo (sRGB), lightly multiplied by ambient occlusion
#   <id>_n.jpg  R,G = tangent-space normal x,y (OpenGL convention), B = roughness
# Also writes tex/manifest.json with each texture's mean albedo, which the shaders use to re-tint per biome.
import io, json, os, sys, urllib.request
from PIL import Image, ImageChops, ImageStat

IDS = sys.argv[1:] or ['dense_sand', 'dry_ground_01', 'dirt', 'rock_face_03', 'cliff_side', 'leafy_grass', 'withered_grass', 'forrest_ground_01', 'snow_02', 'asphalt_02', 'concrete_floor_worn_001']
SIZE = 1024
UA = {'User-Agent': 'asset-fetch/1.0'}
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); out = os.path.join(root, 'tex'); os.makedirs(out, exist_ok=True)
mf = os.path.join(out, 'manifest.json'); man = json.load(open(mf)) if os.path.exists(mf) else {}
get = lambda u: urllib.request.urlopen(urllib.request.Request(u, headers=UA), timeout=60).read()
for tid in IDS:
    f = json.loads(get('https://api.polyhaven.com/files/' + tid))
    img = lambda k: Image.open(io.BytesIO(get(f[k]['1k']['jpg']['url']))).convert('RGB').resize((SIZE, SIZE), Image.LANCZOS)
    diff, nor, arm = img('Diffuse'), img('nor_gl'), img('arm')
    ao, rough, _ = arm.split()
    ao = ao.point(lambda v: 128 + v // 2)
    alb = ImageChops.multiply(diff, Image.merge('RGB', (ao, ao, ao)))
    alb.save(os.path.join(out, tid + '_a.jpg'), quality=82, optimize=True)
    nx, ny, _ = nor.split()
    Image.merge('RGB', (nx, ny, rough)).save(os.path.join(out, tid + '_n.jpg'), quality=86, optimize=True, subsampling=0)
    man[tid] = [round(v / 255, 4) for v in ImageStat.Stat(alb).mean]
    json.dump(man, open(mf, 'w'), indent=0, sort_keys=True)
    print(tid, man[tid], flush=True)
