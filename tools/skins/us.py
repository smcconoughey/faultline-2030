# The United States console: python3 tools/skins/us.py rust/desktop/assets/skins
# Needs numpy, scipy and pillow, and a stencil face to spray the lettering with
# (Saira Stencil One, OFL; FL_STENCIL names the file). FL_PARTS=<dir> also
# saves every part as a picture. skin.rs knows the measures given here.
import gzip
import os
import sys

import numpy as np
from PIL import Image

from steel import *

F = os.environ.get('FL_STENCIL', 'saira-stencil-one.ttf')
OUT = sys.argv[1] if len(sys.argv) > 1 else '.'
INK, CHALK = 0x1b1a17, 0xd9d3bf
LIP = 14  # room over the deck for its grab rails
DECK, MAP_W, MAP_H, CARD_W, CARD_H = 160, 258, 282, 466, 176
POD_W, POD_H = 640, 64
PAINT = Mat(0x474a44, 0.0, 0.42, 0.35, dirt=0.8)
BLANK = Mat(0x3b3f38, 0.0, 0.3, 0.8)
parts = {}


def save(name, s, **k):
    keep(name, *s.render(**k))


def keep(name, rgb, a):
    # Colour runs on past the edge, or the JPEG bleeds black into it.
    if (a > 0.5).any():
        near = nd.distance_transform_edt(a < 0.5, return_distances=False, return_indices=True)
        rgb = np.where((a < 0.5)[..., None], rgb[tuple(near)], rgb)
    parts[name] = rgb, a
    if os.environ.get('FL_PARTS'):
        image(rgb, a).save(f"{os.environ['FL_PARTS']}/{name}.png")


def pack():
    """us.jpg holds the colours of all parts, us.a.gz what covers, us.txt where each is."""
    W, gap = max(1296, max(a.shape[1] for _, a in parts.values())), 8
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
    im = Image.fromarray((np.clip(rgb, 0, 1) * 255 + 0.5).astype(np.uint8))
    im.save(f'{OUT}/us.jpg', quality=86, optimize=True)
    # Each byte as the step from the one before it: mostly zeros.
    flat = (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    flat = np.diff(flat.astype(np.int16), axis=1, prepend=0).astype(np.uint8)
    with open(f'{OUT}/us.a.gz', 'wb') as f:
        f.write(gzip.compress(flat.tobytes(), 9, mtime=0))
    with open(f'{OUT}/us.txt', 'w') as f:
        f.writelines(f'{n} {x} {y} {w} {h}\n' for n, (x, y, w, h) in at.items())
    print(im.size, {n: os.path.getsize(f'{OUT}/{n}') for n in ('us.jpg', 'us.a.gz', 'us.txt')})


def plug(s, x, y, dx, dy, r=7.0, n=13, z=3.0):
    """A round connector seen from the side, from (x, y) along (dx, dy)."""
    at = lambda t: (x + dx * t, y + dy * t)
    s.tube([at(0), at(n)], r, z, STEEL)
    s.tube([at(n * .22), at(n * .62)], r + 1.3, z, DARK, ribs=1, every=1.5, depth=0.35)


def handle(s, x0, x1, y, top):
    """A grab rail on two feet along the top edge, the paint under it worn off."""
    p = s.bezier((x0, top + 5), (x0, y), (x0, y), (x0 + 14, y), 10) + s.bezier((x1 - 14, y), (x1, y), (x1, y), (x1, top + 5), 10)
    s.tube(p, 2.8, 12, STEEL)
    for x in (x0, x1):
        s.slab(s.rect(x - 6.5, top + 1.5, x + 6.5, top + 10.5, 2), 11, 14, 1.5, DARK)
    s.rub((x0 + x1) / 2, top + 3, (x1 - x0) * .42, 6, 0.42)


def latch(s, x, y, z):
    """A toggle latch holding two boxes together."""
    s.slab(s.rect(x - 15, y - 7, x + 15, y + 7, 2), z, z + 2, 1.2, DARK)
    s.slab(s.rect(x - 13, y - 3.6, x + 8, y + 3.6, 2.5), z + 2, z + 6, 2.2, STEEL)
    s.slab(s.circle(x + 9, y, 4.6), z + 2, z + 7, 2.5, STEEL)
    s.groove(np.maximum(np.abs(s.x - x + 4), np.abs(s.y - y) - 3), 0.6, 1.2)


def display(s, x0, y0, x1, y1, z):
    """A dark glass sunk in a black bezel; x0.. is the glass itself."""
    s.slab(s.rect(x0 - 10, y0 - 9, x1 + 10, y1 + 8, 8), z, z + 4, 3.4, BLACK)
    s.slab(s.rect(x0 - 3, y0 - 3, x1 + 3, y1 + 3, 4), z + 4, z - 8, 4.0, BLACK)
    s.slab(s.rect(x0, y0, x1, y1, 2), z - 8, z - 8, 1, GLASS)


def deck(w, seed, wrap=False, left=False, right=False):
    """The run of console between the map and the card, with its tray."""
    s = Sheet(w, DECK + LIP, seed, wrap)
    s.slab(s.rect(-50, LIP, w + 50, DECK + LIP + 60), 0, 13, 6.5, TAN)
    s.groove(s.y - (LIP + 16.6), 0.7, 2.4)
    x0, x1 = (19 if left else -60), (w - 19 if right else w + 60)
    s.slab(s.rect(x0 - 8, LIP + 18.5, x1 + 8, DECK + LIP - 1.5, 7), 13, 16, 2.6, BLACK)
    s.slab(s.rect(x0 - 3, LIP + 22, x1 + 3, DECK + LIP - 5, 4), 16, 4, 3.4, BLACK)
    s.slab(s.rect(x0, LIP + 25, x1, DECK + LIP - 8, 2), 4, 4, 1, GLASS)
    return s


def build():
    # ---- the map set ----
    s = Sheet(MAP_W, MAP_H, 21)
    W, H = MAP_W, MAP_H
    body = s.poly([(-40, 5), (W - 32, 5), (W - 2, 35), (W - 2, H + 40), (-40, H + 40)], 3)
    body = s.nick(s.nick(body, 150, 4, 13, 2.6), W + 1, 150, 9, 2.4)
    s.slab(body, 0, 19, 8.0, TAN)
    s.groove(np.maximum(np.abs(s.x - (W - 18.5)), 52 - s.y), 0.7, 2.2)
    s.slab(s.rect(6, 14, W - 37, 46, 5), 19, 16, 2.4, BLACK)
    display(s, 17, 60, 229, 272, 19)
    for y in (62, 126, 202, 268):
        s.bolt(W - 11, y, 3.0, 2.2)
    s.text(F, 'MAP', W - 11, 164, 9.5, INK, 0.95, turn=90)
    # Somebody keeps count.
    for x in (0, 3, 6, 9):
        s.paint(s.cover(s.path([(W - 16 + x, 219 + x * .2), (W - 15.4 + x, 229 - x * .1)])[0] - 0.6), CHALK, 0.75)
    s.paint(s.cover(s.path([(W - 17.5, 227), (W - 4.5, 221)])[0] - 0.6), CHALK, 0.75)
    s.rub(W - 24, 14, 26, 12, 0.5)
    s.rub(12, 8, 40, 5, 0.3)
    s.dent(W - 12, 98, 5.5, 2.6)
    save('map', s)

    # Its lead, which runs down behind the deck.
    s = Sheet(56, 200, 22)
    p = s.bezier((8, 14), (44, 14), (42, 30), (42, 70)) + [[42, 210]]
    s.tube(p, 4.2, 5, RUBBER, ribs=1, every=1.7, depth=0.18)
    plug(s, -2, 14, 1, 0, 6.6, 14, 8)
    save('lead', s)

    # ---- the deck ----
    s = deck(480, 11, wrap=True)
    for x in (40, 200, 280, 440):
        s.bolt(x, LIP + 9.6, 2.8, 2.0)
    s.groove(np.maximum(np.abs(s.x - 240), s.y - LIP - 16), 0.7, 2.4)
    s.dent(338, LIP + 5, 9, 2.4, 0.6)
    s.rub(120, LIP + 2, 46, 5, 0.34)
    save('deck', s)
    s = deck(176, 13, left=True)
    s.slab(s.rect(33.5, LIP - 3, 50.5, LIP + 10, 3), 6, 18, 3.0, DARK)
    s.groove(np.maximum(np.abs(s.y - LIP - 1), np.abs(s.x - 42) - 9), 0.6, 1.2)
    s.text(F, 'ORDERS', 116, LIP + 10, 9.5, INK, 0.95, 'mm', 0.12)
    handle(s, 72, 160, 6, LIP)
    s.bolt(20, LIP + 9.6, 2.8, 2.0)
    save('deck_l', s)
    s = deck(176, 14, right=True)
    s.hazard(np.maximum(np.abs(s.x - 100) - 40, np.abs(s.y - LIP - 9.2) - 4.2), w=6)
    # The seat of the key that folds the console.
    s.slab(s.rect(81, LIP + 1.6, 119, LIP + 16.4, 3), 13, 10, 1.6, DARK)
    handle(s, 14, 48, 6, LIP)
    s.bolt(148, LIP + 9.6, 2.8, 2.0)
    s.rub(100, LIP + 8, 34, 8, 0.3)
    save('deck_r', s)

    # ---- the card ----
    s = Sheet(CARD_W, CARD_H, 31)
    W, H = CARD_W, CARD_H
    body = s.poly([(12, 26), (32, 6), (W + 40, 6), (W + 40, H + 40), (12, H + 40)], 3)
    s.slab(s.nick(body, 262, 4, 12, 2.4), 0, 19, 8.0, TAN)
    display(s, 35, 34, W - 16, H - 11, 19)
    for x in (44, W - 128):
        s.bolt(x, 15.6, 2.8, 2.0)
    s.text(F, 'UNIT', 94, 16, 9.5, INK, 0.95, 'mm', 0.12)
    s.text(F, 'JTF LANCER  07', 176, 16, 7.5, INK, 0.8, 'lm', 0.08)
    s.rub(26, 12, 16, 12, 0.5)
    for y in (76, 142):
        latch(s, 15, y, 19)
    save('card', s)
    # Its end, where the screen goes on past it.
    s = Sheet(14, CARD_H, 32)
    s.slab(s.poly([(-40, 6), (2, 6), (12, 16), (12, H + 40), (-40, H + 40)], 3), 0, 19, 8.0, TAN)
    save('end', s)

    # ---- the instrument box ----
    s = Sheet(POD_W, POD_H, 41)
    W, H = POD_W, POD_H
    body = s.poly([(4, H + 30), (4, 26), (22, 8), (196, 8), (205, 3), (W - 205, 3), (W - 196, 8), (W - 22, 8), (W - 4, 26), (W - 4, H + 30)], 2)
    s.slab(s.nick(body, 470, 6, 11, 2.2), 4, 24, 7.0, GREEN)
    s.slab(s.rect(211, 11, W - 211, H - 8, 6), 24, 28, 2.8, BLACK)
    s.slab(s.rect(217.5, 16, W - 217.5, H - 13, 3), 28, 16, 3.0, BLACK)
    s.slab(s.rect(220, 18.5, W - 220, H - 15.5, 2), 16, 16, 1, GLASS)
    for x0, x1 in ((24, 199), (W - 199, W - 24)):
        s.slab(s.rect(x0, 15, x1, H - 9, 5), 24, 27, 2.4, BLACK)
        s.slab(s.rect(x0 + 5, 20, x1 - 5, H - 14, 3), 27, 18, 2.6, BLACK)
        s.slab(s.rect(x0 + 7, 22, x1 - 7, H - 16, 2), 18, 18, 1, GLASS)
    for x in (13.5, W - 13.5):
        s.bolt(x, 34, 2.8, 2.0)
    s.rub(22, 12, 20, 9, 0.4)
    s.rub(W - 210, 6, 22, 6, 0.4)
    save('pod', s)

    # ---- powers: one mount of the rack, the end of its rail, the rail alone ----
    for name in ('mount', 'mount_sw', 'rail'):
        s = Sheet(112, 62, 51 + len(name))
        s.slab(s.rect(92, -20, 140, 90, 0), 0, 9, 3.6, TAN)
        if name == 'rail':
            s.bolt(103, 31, 2.6, 1.8)
            save(name, s)
            continue
        frame = s.rect(3, 1.5, 103, 60.5, 6)
        sw = name == 'mount_sw'
        s.slab(frame, 6, 18, 1.8 if sw else 4.4, TAN)
        if sw:
            s.hazard(np.maximum(frame + 0.8, -s.rect(8, 6, 98, 56, 3)), w=5)
        s.slab(s.rect(8, 6, 98, 56, 3), 18, 11, 2.5, BLACK)
        s.slab(s.rect(10, 8, 96, 54, 2), 11, 11, 1, GLASS)
        s.bolt(107, 13, 2.3, 1.6)
        s.bolt(107, 49, 2.3, 1.6)
        save(name, s, wear=0.6 if sw else 1.0)
    s = Sheet(112, 12, 52)
    s.slab(s.poly([(92, 40), (92, 9), (99, 2), (150, 2), (150, 40)], 1), 0, 9, 3.6, TAN)
    save('rack', s)

    # ---- rims round pictures: at rest, lit, pressed in; cut from the corners inward ----
    for name, z0, z1, m in (('rim', 0, 5.5, STEEL), ('rim_on', 0, 5.5, BRASS), ('rim_in', 3, -1.5, STEEL)):
        w, h = 164, 134
        s = Sheet(w, h, 61)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 4), z0, z1, 3.0 if z1 < 0 else 2.2, m)
        s.slab(s.rect(3.8, 3.8, w - 3.8, h - 3.8, 2), z1, z1 - 3.5, 1.4, DARK)
        rgb, a = s.render(wear=0.6, dirt=0.7, light=1.12 if z1 > 0 else 0.92)
        # The rim's own shadow on the picture under it.
        hole = 1 - np.clip(s.rect(4.4, 4.4, w - 4.4, h - 4.4, 1.6) * S + 0.5, 0, 1)
        d = np.minimum(np.minimum(s.x - 4.4, w - 4.4 - s.x) * 1.4, np.minimum((s.y - 4.4) * (0.8 if z1 > 0 else 0.4), (h - 4.4 - s.y) * 2))
        dim = 0.62 * np.exp(-np.clip(d, 0, None) / 1.8)
        keep(name, rgb * (1 - hole[..., None]), a * (1 - hole) + dim * hole)

    # ---- a push button, up and pressed; a blank plate; a key; a data plate ----
    for name, z in (('btn', 10.0), ('btn_in', -3.0)):
        w, h = 116, 72
        s = Sheet(w, h, 81)
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 5), 0, 0.6, 1, HOLE)
        up = s.rect(2, 2, w - 2, h - 2, 5)
        s.slab(up, 0, z, 6.0, PAINT)
        if z > 0:
            s.H -= 1.1 * np.clip(-up / 22, 0, 1)
        s.rub(w / 2, h / 2, w * .3, h * .3, 0.10)
        save(name, s, wear=0.62, dirt=0.8)
    for i, name in enumerate(('blank', 'blank_b')):
        w, h = 116, 72
        s = Sheet(w, h, 87 + i)
        s.slab(s.rect(0.6, 0.6, w - .6, h - .6, 3), 0, 3.6, 2.0, BLANK)
        for x, y in ((8, 8), (w - 8, h - 8)) if i else ((8, h - 8), (w - 8, 8)):
            s.bolt(x, y, 2.5, 1.6, kind='slot')
        s.rub(26 if i else 88, 14, 18, 12, 0.24)
        save(name, s, light=0.8, dirt=1.2)
    for name, z in (('key', 7.0), ('key_in', -2.0)):
        w, h = 170, 34
        s = Sheet(w, h, 82)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 4), 0, 0.5, 1, HOLE)
        s.slab(s.rect(1.8, 1.8, w - 1.8, h - 1.8, 3.5), 0, z, 3.6, PAINT)
        save(name, s, wear=0.55, dirt=0.7)
    w, h = 760, 40
    s = Sheet(w, h, 71)
    s.slab(s.nick(s.rect(1, 1, w - 1, h - 1, 6), w - 90, h, 9, 2), 0, 11, 4.2, TAN)
    s.slab(s.rect(6, 6, w - 6, h - 6, 4), 11, 5, 2.6, BLACK)
    s.slab(s.rect(8, 8, w - 8, h - 8, 3), 5, 5, 1, GLASS)
    save('plate', s)
    pack()


build()
