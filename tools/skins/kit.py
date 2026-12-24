# What every nation's console shares: its measures, and the packing of its parts.
# A script in tools/skins paints the parts named in PARTS and calls Kit.pack().
import gzip
import os

import numpy as np
from PIL import Image
from scipy import ndimage as nd

from steel import S, image

# In interface points. skin.rs reads what a nation changes from its .style file.
STYLE = dict(
    map_size=(258, 282), map_glass=(17, 60, 229, 272), map_keys=(8, 16, 219, 44),
    card_size=(466, 176), card_glass=(35, 34, 450, 165),
    lip=(14,), well=(19, 25, 19, 152),        # tray: in from the left end, down from the deck's top, in from the right end, its foot
    pod_size=(640, 64), pod_sink=(18,), pod_at=(0.5,),
    pod_power=(31, 22, 192, 48), pod_money=(220, 18.5, 420, 48.5), pod_supply=(448, 22, 609, 48),
    meter='lamps',                            # lamps | needle | bulbs | strip
    scan=(1,),
    text=0xf1eddf, dim=0xc0bba6, line=0x5e5f54, gold=0xffcd48, good=0x60de80, warn=0xe6be54, bad=0xf05a48, name=0x7eb2f0,
    glass=0x0b0f0c,
)
DECK = 160
FIXED = {'lead': (56, 200), 'end': (14, None), 'deck': (480, None), 'deck_l': (176, None), 'deck_r': (176, None),
         'rim': (164, 134), 'rim_on': (164, 134), 'rim_in': (164, 134), 'btn': (116, 72), 'btn_in': (116, 72),
         'blank': (116, 72), 'blank_b': (116, 72), 'mount': (112, 62), 'mount_sw': (112, 62), 'rail': (112, 62),
         'plate': (760, 40), 'key': (170, 34), 'key_in': (170, 34), 'rack': (112, 12)}


class Kit:
    def __init__(self, name, out, **style):
        unknown = set(style) - set(STYLE)
        assert not unknown, unknown
        self.name, self.out, self.style, self.parts = name, out, {**STYLE, **style}, {}
        self.own = style

    def save(self, name, sheet, **k):
        self.keep(name, *sheet.render(**k))

    def keep(self, name, rgb, a):
        # Colour runs on past the edge, or the JPEG bleeds black into it.
        if (a > 0.5).any():
            near = nd.distance_transform_edt(a < 0.5, return_distances=False, return_indices=True)
            rgb = np.where((a < 0.5)[..., None], rgb[tuple(near)], rgb)
        self.parts[name] = rgb.astype(np.float32), a.astype(np.float32)
        if os.environ.get('FL_PARTS'):
            image(rgb, a).save(f"{os.environ['FL_PARTS']}/{name}.png")

    def size(self, name):
        lip = self.style['lip'][0]
        if name in ('map', 'card', 'pod'):
            return self.style[name + '_size']
        w, h = FIXED[name]
        return w, h or (self.style['card_size'][1] if name == 'end' else DECK + lip)

    def check(self):
        for n in ('map', 'card', 'pod', *FIXED):
            assert n in self.parts, f'{n} is missing'
            w, h = self.size(n)
            assert self.parts[n][1].shape == (round(h * S), round(w * S)), (n, self.parts[n][1].shape, 'wanted', (h * S, w * S))
        x0, y0, x1, y1 = self.style['map_glass']
        assert x1 - x0 >= 208 and y1 - y0 >= 208, 'map glass too small'
        x0, y0, x1, y1 = self.style['card_glass']
        assert x1 - x0 >= 400 and y1 - y0 >= 124, 'card glass too small'
        assert self.style['well'][3] - self.style['well'][1] >= 126, 'two rows of tiles must fit the tray'

    def pack(self):
        """<name>.jpg: colours of all parts; .a.gz: what covers; .txt: where each is; .style: its own measures."""
        self.check()
        parts, W, gap = self.parts, max(1296, max(a.shape[1] for _, a in self.parts.values())), 8
        at, x, y, row = {}, 0, 0, 0
        for n in sorted(parts, key=lambda n: (-parts[n][1].shape[0], -parts[n][1].shape[1])):
            h, w = parts[n][1].shape
            if x + w > W:
                x, y, row = 0, y + row + gap, 0
            at[n] = (x, y, w, h)
            x, row = x + w + gap, max(row, h)
        H = y + row
        rgb, a = np.zeros((H, W, 3), np.float32), np.zeros((H, W), np.float32)
        for n, (x, y, w, h) in at.items():
            rgb[y:y + h, x:x + w], a[y:y + h, x:x + w] = parts[n]
        f = f'{self.out}/{self.name}'
        im = Image.fromarray((np.clip(rgb, 0, 1) * 255 + 0.5).astype(np.uint8))
        im.save(f + '.jpg', quality=86, optimize=True)
        # Each byte as the step from the one before it: mostly zeros.
        flat = (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
        flat = np.diff(flat.astype(np.int16), axis=1, prepend=0).astype(np.uint8)
        with open(f + '.a.gz', 'wb') as o:
            o.write(gzip.compress(flat.tobytes(), 9, mtime=0))
        with open(f + '.txt', 'w') as o:
            o.writelines(f'{n} {x} {y} {w} {h}\n' for n, (x, y, w, h) in at.items())
        with open(f + '.style', 'w') as o:
            for k, v in self.own.items():
                o.write(f'{k} ' + (v if isinstance(v, str) else f'{v:06x}' if isinstance(v, int) else ' '.join(f'{n:g}' for n in v)) + '\n')
        print(im.size, {e: os.path.getsize(f + e) for e in ('.jpg', '.a.gz', '.txt', '.style')})
