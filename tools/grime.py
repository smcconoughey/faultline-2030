#!/usr/bin/env python3
"""Paints the two sheets of wear the desktop client lays over buildings and
vehicles (rust/desktop/src/wear.rs) into rust/desktop/assets/tex/grime.rgba.gz.
Needs numpy and Pillow. All of it is worked out here, nothing comes from photos.

Sheet 1, repeating, six metres wide on a building:
  r  rain streaks, hung from the top edge of the sheet
  g  dried puddles and spills, darkest at their rim
  b  how readily paint comes off, 0 to 1: compare with how worn a thing is
  a  broad light and dark clouds
Sheet 2: marks, four by four, in alpha: ten stencilled digits, an arrow, bars,
then soot, rust, tyre tracks and oil.
"""
import gzip, os, struct, sys
import numpy as np
from PIL import Image, ImageDraw

N = 512
rng = np.random.default_rng(20300)
yy, xx = np.mgrid[0:N, 0:N].astype(np.float32)


def noise(cells, seed):
    """Smooth repeating noise with `cells` lumps across, 0 to 1."""
    r = np.random.default_rng(seed)
    cx, cy = (cells, cells) if np.isscalar(cells) else cells
    g = r.random((cy, cx)).astype(np.float32)
    x, y = xx / N * cx, yy / N * cy
    ix, iy = x.astype(int), y.astype(int)
    fx, fy = x - ix, y - iy
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    at = lambda a, b: g[b % cy, a % cx]
    return (at(ix, iy) * (1 - fx) + at(ix + 1, iy) * fx) * (1 - fy) + (at(ix, iy + 1) * (1 - fx) + at(ix + 1, iy + 1) * fx) * fy


def cloud(cells, seed, octaves=4, fall=0.55):
    out, k, s = 0, 1.0, 0
    for o in range(octaves):
        out, s, k = out + noise(cells * 2 ** o, seed + o) * k, s + k, k * fall
    return out / s


def level(a, lo=2, hi=98):
    lo, hi = np.percentile(a, [lo, hi])
    return np.clip((a - lo) / (hi - lo), 0, 1)


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def streaks():
    """Water finds the same few places along an edge again and again."""
    out = np.zeros((N, N), np.float32)
    down = yy / N
    wob = (noise((6, 9), 3) - 0.5) * 7
    threads = noise((74, 3), 4) * 0.6 + noise((31, 2), 5) * 0.4
    for group in range(3):
        # One broad stain at each place, a few thin ones beside it.
        at, much = (group + rng.uniform(0.15, 0.85)) * N / 3, rng.uniform(0.75, 1)
        for thin in range(rng.integers(3, 5)):
            x0 = at + (rng.normal(0, 24) if thin else 0)
            w, l = (rng.uniform(4, 9), rng.uniform(0.2, 0.6)) if thin else (rng.uniform(24, 46), rng.uniform(0.55, 1.05))
            d = np.abs((xx + wob - x0 + N / 2) % N - N / 2)
            # Narrower and paler the further down it gets, with a harder left or right side.
            width = w * (1 - 0.6 * np.clip(down / l, 0, 1)) * (0.9 + 0.2 * noise((3, 14), 100 + group * 8 + thin))
            body = 1 - step(width * 0.6, width * 1.1 + 0.8, d + (0 if thin else (threads - 0.5) * 26))
            run = np.clip(1 - down / l - (0 if thin else (threads - 0.35) * 0.5), 0, 1) ** 0.9
            out = 1 - (1 - out) * (1 - body * run * much * (rng.uniform(0.4, 0.7) if thin else 0.9))
    lip = np.exp(-down * 30) * (0.35 + 0.5 * noise((24, 3), 8))
    out = 1 - (1 - out) * (1 - lip)
    return np.clip(out * (0.72 + 0.5 * noise((40, 10), 9)), 0, 1)


def spills():
    """Where water stood and dried: a pale middle, and a rim that comes and goes."""
    bend = (cloud(4, 20, 5, 0.6) - 0.5) * 1.9
    near, much = np.full((N, N), 9, np.float32), np.zeros((N, N), np.float32)
    for n in range(6):
        cx, cy = (n % 2 + rng.uniform(0.2, 0.8)) * N / 2, (n // 2 + rng.uniform(0.2, 0.8)) * N / 3
        r, k, a, q = rng.uniform(44, 92), rng.uniform(0.5, 0.95), rng.uniform(0, np.pi), rng.uniform(0.45, 1)
        dx, dy = (xx - cx + N / 2) % N - N / 2, (yy - cy + N / 2) % N - N / 2
        u, v = dx * np.cos(a) + dy * np.sin(a), (dy * np.cos(a) - dx * np.sin(a)) / k
        d = np.hypot(u, v) / r + bend * min(1.15, 50 / r + 0.5)
        much = np.where(d < near, q, much)
        near = np.minimum(near, d)
    much = np.asarray(Image.fromarray((much * 255).astype(np.uint8)).resize((64, 64)).resize((N, N), Image.BICUBIC), np.float32) / 255
    inside = 1 - step(0.9, 1.02, near)
    rim = np.exp(-((near - 0.9) / 0.075) ** 2) * step(0.35, 0.7, noise((11, 11), 29))
    out = np.clip(inside * (0.42 + 0.34 * step(0.0, 0.95, near)) + rim * inside * 0.45, 0, 1) * much
    # Drops thrown wide of them.
    for _ in range(14):
        cx, cy, r = *rng.uniform(0, N, 2), rng.uniform(1.5, 4.5) * rng.uniform(0.6, 1.6)
        d = np.hypot((xx - cx + N / 2) % N - N / 2, (yy - cy + N / 2) % N - N / 2)
        out = np.maximum(out, (1 - step(r * 0.7, r * 1.3 + 0.6, d)) * rng.uniform(0.2, 0.55))
    return np.clip(out * 1.15, 0, 1)


def comes_off():
    """High where paint lifts first: ragged flakes bunched together, and scratches."""
    big, mid, fine = cloud(4, 40, 3), cloud(17, 50, 3), cloud(52, 60, 2)
    a = level(big) * 0.42 + level(mid) * 0.36 + level(fine) * 0.22
    im = Image.new('L', (N * 2, N * 2), 0)
    d = ImageDraw.Draw(im)
    for _ in range(70):
        x, y, t, l = rng.uniform(0, N), rng.uniform(0, N), rng.normal(0, 0.5) + (np.pi / 2 if rng.random() < 0.3 else 0), rng.uniform(10, 70)
        for ox in (0, N):
            for oy in (0, N):
                d.line([(x + ox, y + oy), (x + ox + np.cos(t) * l, y + oy + np.sin(t) * l)], fill=int(rng.uniform(120, 255)), width=int(rng.integers(1, 3)))
    s = np.asarray(im, np.float32) / 255
    s = np.maximum(np.maximum(s[:N, :N], s[N:, :N]), np.maximum(s[:N, N:], s[N:, N:]))
    # Spread out evenly, so "a tenth worn" takes the top tenth.
    a = np.maximum(a, a * 0.75 + s * 0.42)
    return (np.argsort(np.argsort(a.ravel())).reshape(N, N) / (N * N - 1)).astype(np.float32)


GLYPHS = '0123456789'


def marks():
    """Digits cut as a stencil is: straight strokes, cut corners, bridges."""
    S, C = 4, 128
    im = Image.new('L', (N * S, N * S), 0)
    d = ImageDraw.Draw(im)
    x0, x1, y0, ym, y1, w = 26, 102, 10, 64, 118, 21
    seg = {
        'a': [(x0, y0), (x1, y0), (x1, y0 + w), (x0, y0 + w)], 'g': [(x0, ym - w / 2), (x1, ym - w / 2), (x1, ym + w / 2), (x0, ym + w / 2)],
        'd': [(x0, y1 - w), (x1, y1 - w), (x1, y1), (x0, y1)], 'f': [(x0, y0), (x0 + w, y0), (x0 + w, ym), (x0, ym)], 'e': [(x0, ym), (x0 + w, ym), (x0 + w, y1), (x0, y1)],
        'b': [(x1 - w, y0), (x1, y0), (x1, ym), (x1 - w, ym)], 'c': [(x1 - w, ym), (x1, ym), (x1, y1), (x1 - w, y1)],
    }
    lit = {'0': 'abcdef', '1': '', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': '', '8': 'abcdefg', '9': 'gfabcd'}
    round_at = {'0': 'tl tr bl br', '2': 'tl tr bl', '3': 'tl tr br bl', '5': 'br bl', '6': 'tl tr bl br', '8': 'tl tr bl br', '9': 'tl tr bl br'}
    for i, ch in enumerate(GLYPHS):
        ox, oy = (i % 4) * C, (i // 4) * C
        put = lambda pts, f=255: d.polygon([((ox + p) * S, (oy + q) * S) for p, q in pts], fill=f)
        for s in lit[ch]:
            put(seg[s])
        if ch == '1':
            put([(56, y0), (78, y0), (78, y1), (56, y1)])
            put([(56, y0), (56, y0 + 24), (38, y0 + 38), (38, y0 + 18)])
        if ch == '7':
            put(seg['a'])
            put([(x1 - 24, y0 + w), (x1, y0 + w), (66, y1), (42, y1)])
        k = 15
        for c in round_at.get(ch, '').split():
            sx, sy, px, py = {'tl': (1, 1, x0, y0), 'tr': (-1, 1, x1, y0), 'bl': (1, -1, x0, y1), 'br': (-1, -1, x1, y1)}[c]
            put([(px - 2 * sx, py - 2 * sy), (px + k * sx, py - 2 * sy), (px - 2 * sx, py + k * sy)], 0)
        # The bridges that hold a stencil's middle in place.
        if ch in '0689':
            put([(60, y0 - 2), (68, y0 - 2), (68, y0 + w + 2), (60, y0 + w + 2)], 0)
            put([(60, y1 - w - 2), (68, y1 - w - 2), (68, y1 + 2), (60, y1 + 2)], 0)
    box = lambda i: ((i % 4) * C, (i // 4) * C)
    # 10 an arrow, 11 bars.
    ox, oy = box(10)
    d.polygon([((ox + p) * S, (oy + q) * S) for p, q in [(64, 10), (106, 58), (80, 58), (80, 118), (48, 118), (48, 58), (22, 58)]], fill=255)
    ox, oy = box(11)
    for q in range(4):
        d.rectangle([(ox + 14) * S, (oy + 14 + q * 28) * S, (ox + (114 if q % 2 == 0 else 78)) * S, (oy + 28 + q * 28) * S], fill=255)
    out = np.asarray(im.resize((N, N), Image.LANCZOS), np.float32) / 255
    # 12 soot fanning up from a vent, 13 rust run down from a fitting, 14 the
    # tracks of tyres, fading inwards, 15 oil.
    v, u = np.mgrid[0:C, 0:C].astype(np.float32) / (C - 1)
    n = lambda cells, seed: noise(cells, seed)[:C, :C]
    lump = cloud(14, 90, 3)[:C, :C]
    rise, off = 1 - v, np.abs(u - 0.5)
    soot = (1 - step(0.45, 1.0, off / (0.13 + 0.36 * rise) + (lump - 0.5) * 0.7)) * (1 - step(0.25, 0.98, rise + (lump - 0.5) * 0.5)) * step(0, 0.06, rise)
    comb = noise((70, 5), 95)[:C, :C]
    run = (1 - step(0.5, 1.0, off / (0.46 - 0.2 * v) + (comb - 0.5) * 0.9)) * (1 - step(0.25, 0.98, v + (comb - 0.5) * 0.8))
    tyre = np.zeros((C, C), np.float32)
    for at, a in ((0.2, 1), (0.74, 0.9), (0.33, 0.55), (0.87, 0.6)):
        bent = at + 0.05 * np.sin(rise * 3 + at * 9) * rise
        tyre = np.maximum(tyre, a * (1 - step(0.05, 0.085, np.abs(u - bent))))
    tyre *= (1 - step(0.35, 0.98, rise + (lump - 0.5) * 0.5)) * (0.62 + 0.5 * lump) * step(0, 0.12, rise)
    r = np.hypot(u - 0.5, v - 0.5) * 2 + (cloud(9, 97, 3)[:C, :C] - 0.5) * 1.1
    oil = (1 - step(0.55, 0.78, r)) * (0.6 + 0.4 * step(0.0, 0.6, r))
    for i, a in enumerate((soot, run, tyre, oil)):
        a = np.clip(a, 0, 1) * step(0, 0.03, np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)))
        out[3 * C:, i * C:(i + 1) * C] = a
    return out


def srgb(a):
    """What the shader reads back as `a` from an sRGB texture."""
    a = np.clip(a, 0, 1)
    return np.where(a <= 0.0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - 0.055)


one = np.stack([srgb(streaks()), srgb(spills()), srgb(comes_off()), level(cloud(3, 70, 5, 0.62), 1, 99)], 2)
m = marks()
two = np.stack([np.ones_like(m)] * 3 + [m], 2)
raw = (np.stack([one, two]) * 255 + 0.5).astype(np.uint8)
out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), '../rust/desktop/assets/tex/grime.rgba.gz')
with open(out, 'wb') as f:
    f.write(gzip.compress(struct.pack('<3I', N, N, 2) + raw.tobytes(), 9, mtime=0))
print(out, os.path.getsize(out))
