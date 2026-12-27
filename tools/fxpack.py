#!/usr/bin/env python3
"""Join the pictures baked by fxbooks.c into the game's effect sheets.

  python3 tools/fxpack.py <folder of <book><seed>.rgba files>

Writes rust/desktop/assets/fx/<sheet>.jpg (light and heat) and <sheet>a.jpg
(opacity). Bake each book at 256 px a cell first: blast 2-3, puff 1-4,
earth 1-2, fire 1, jet 1, column 1.
"""
import os
import sys
import numpy as np
from PIL import Image

SHEETS = [
    ["blast2", "blast3"],
    ["puff1", "puff2", "puff3", "puff4"],
    ["earth1", "earth2", "fire1", "jet1"],
    ["column1"],
]


def load(path):
    with open(path, "rb") as f:
        w, h = np.frombuffer(f.read(8), "<u4")
        return np.frombuffer(f.read(), "u1").reshape(h, w, 4).astype("f4") / 255


def spread(rgb, a):
    """Carry the colour out into the clear parts, so it packs small and
    nothing dark bleeds in at the edges."""
    if rgb.shape[0] < 4:
        return np.where(a > 0, rgb, 0.5)
    h, w = a.shape[:2]
    half = lambda t: t.reshape(h // 2, 2, w // 2, 2, -1).mean((1, 3))
    sa = half(a)
    sc = half(rgb * a) / np.maximum(sa, 1e-5)
    low = spread(sc, np.minimum(sa * 4, 1)).repeat(2, 0).repeat(2, 1)
    k = np.clip(a * 12, 0, 1)
    return low * (1 - k) + rgb * k


src = sys.argv[1]
out = os.path.join(os.path.dirname(__file__), "../rust/desktop/assets/fx")
os.makedirs(out, exist_ok=True)
for name, books in zip("abcd", SHEETS):
    sheet = np.concatenate([load(f"{src}/{b}.rgba") for b in books])
    assert sheet.shape[:2] == (2048, 2048), (name, sheet.shape)
    a = sheet[..., 3:]
    # Within a cell only: neighbours are other moments.
    rgb = sheet[..., :3].copy()
    for y in range(0, 2048, 256):
        for x in range(0, 2048, 256):
            s = np.s_[y:y + 256, x:x + 256]
            rgb[s] = spread(rgb[s], a[s])
    img = lambda v: Image.fromarray((np.clip(v, 0, 1) * 255 + 0.5).astype("u1"))
    img(rgb).save(f"{out}/{name}.jpg", quality=86, subsampling=0, optimize=True)
    img(a[..., 0]).save(f"{out}/{name}a.jpg", quality=88, optimize=True)
    print(name, os.path.getsize(f"{out}/{name}.jpg"), os.path.getsize(f"{out}/{name}a.jpg"))
