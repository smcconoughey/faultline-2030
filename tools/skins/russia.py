# The Russian console: python3 tools/skins/russia.py <folder for the files>
# A cab of welded boxes under thick blue-green enamel, chipped to red primer and dark iron.
# FL_PLATE names the face of the plates (Oswald, SIL Open Font License 1.1).
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as nd
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
from steel import *
from kit import DECK, Kit

F = os.environ.get('FL_PLATE', HERE + '/fonts/Oswald.ttf')
OUT = sys.argv[1]
LIP = 26
MW, MH, CW, CH, PW, PH = 265, 294, 468, 190, 640, 82

ENAMEL = Mat(0x51837d, 0.0, 0.46)
OLDER = Mat(0x5a7f6d, 0.0, 0.40)
NEWER = Mat(0x44767c, 0.0, 0.48)
SOOTY = Mat(0x2c4341, 0.0, 0.30, 0.8)
IRON = Mat(0x34322e, 0.45, 0.36, 0.35)
STEEL = Mat(0x74736d, 0.9, 0.6, 0.0)
BLACK = Mat(0x1c1c1b, 0.05, 0.42, 0.35, dirt=0.7)
FACE = Mat(0x0c0d0d, 0.0, 0.25, 0.0, dirt=0.15)
BAKE = Mat(0x261b16, 0.0, 0.66, 0.0, dirt=0.3)
BRIGHT = Mat(0xa3a096, 0.85, 0.65, 0.0, dirt=0.5)
GUM = Mat(0x171716, 0.0, 0.3, 0.0, dirt=0.7)
GLASS = Mat(0x0a0d0c, 0.0, 0.3, 0.0, dirt=0.2)
RED = Mat(0x6c2a1f, 0.0, 0.5, 0.75)
YELLOW = Mat(0xd09a22, 0.0, 0.45, 0.8)
CREAM, SOOT = 0xe2dcc4, 0x14120f


class Cab(Sheet):
    def __init__(self, *a, **k):
        super().__init__(*a, **k)
        self.grease, self.keepink = np.zeros(self.shape, np.float32), np.zeros(self.shape, np.float32)
        self.hold = np.zeros(self.shape, np.float32)

    # ---- flakes ----
    def cells(self, size):
        """Broken cells about `size` across, a number 0 to 1 for each."""
        n = max(8, int(self.w * self.h / (size * size)))
        p = self.rng.uniform(0, 1, (n, 2)) * (self.w, self.h)
        v = self.rng.uniform(0, 1, n)
        if self.wrap:
            p = np.concatenate([p, p + (self.w, 0), p - (self.w, 0)])
            v = np.tile(v, 3)
        wob = (self.fbm(size * 0.8, 3) - 0.5) * size * 1.6, (self.fbm(size * 0.8, 3) - 0.5) * size * 1.6
        q = np.stack([self.x + wob[0], self.y + wob[1]], -1).reshape(-1, 2)
        return v[cKDTree(p).query(q)[1]].reshape(self.shape).astype(np.float32)

    # ---- fixtures ----
    def rivet(self, x, y, r=2.9, z=2.5, bare=0.0):
        w = np.s_[max(0, int((y - r * 2.4) * S)):int((y + r * 2.4) * S) + 1, max(0, int((x - r * 2.4) * S)):int((x + r * 2.4) * S) + 1]
        if self.x[w].size == 0:
            return
        d = np.hypot(self.x[w] - x, self.y[w] - y)
        on = self.A[w] > 0.5
        self.H[w] += z * np.sqrt(np.clip(1 - (d / r) ** 2, 0, 1)) * on
        self.extra[w] = np.maximum(self.extra[w], 0.8 * np.exp(-((d - r - 0.35) / 0.55) ** 2))
        self.hold[w] = np.maximum(self.hold[w], np.clip(1.4 - d / r, 0, 1) * (0.1 if bare else 1.0))

    def row(self, x0, y0, x1, y1, step, **k):
        n = max(1, round(float(np.hypot(x1 - x0, y1 - y0)) / step))
        for i in range(n + 1):
            t = i / n
            self.rivet(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, bare=0.75 if self.rng.random() < 0.22 else 0.0, **k)

    def weld(self, pts, r=2.3, z=1.5):
        d, along = self.path(pts)
        c = self.cover(d - r) * self.A
        lump = 0.5 + 0.5 * np.cos((along - 0.55 * d * d / r) * 2 * np.pi / 2.1)
        self.H += c * (z * np.sqrt(np.clip(1 - (d / r) ** 2, 0, 1)) * (0.75 + 0.35 * lump) + 0.35 * lump)
        self.extra = np.maximum(self.extra, 0.6 * np.exp(-((d - r) / 0.8) ** 2))
        self.hold = np.maximum(self.hold, 0.75 * c)

    def drip(self, x, y, n, w=1.6, a=0.8):
        """Grease that ran down from (x, y)."""
        t = (self.y - y) / n
        cx = x + 0.9 * np.sin(self.y * 0.21 + x) + 0.5 * np.sin(self.y * 0.57 + 2 * x)
        k = np.exp(-((self.x - cx) / (w * (1.1 - 0.6 * np.clip(t, 0, 1)))) ** 2) * (t > 0) * np.clip(1 - t, 0, 1) ** 0.8
        self.grease = np.maximum(self.grease, a * k)

    def smear(self, x, y, rx, ry, a=0.6):
        self.grease = np.maximum(self.grease, a * np.exp(-((self.x - x) / rx) ** 2 - ((self.y - y) / ry) ** 2))

    def hose(self, pts, r, z, m=None, ribs=True):
        self.tube(pts, r, z, m or IRON, ribs=1 if ribs else 0, every=2.2, depth=0.42)

    def clamp(self, x, y, r, z, flat=True, w=3.2):
        """A saddle over a pipe that runs flat (or upright), a screw at each foot."""
        a, b = (self.x - x, self.y - y) if flat else (self.y - y, self.x - x)
        foot = r + 5.5
        d = np.maximum(np.abs(a) - w, np.abs(b) - foot)
        h = z + 1.2 + np.sqrt(np.clip((r + 0.6) ** 2 - b * b, 0, None))
        self.lay(self.cover(d) * (self.A > 0.02), h, ENAMEL, solid=False)
        self.extra = np.maximum(self.extra, 0.5 * np.exp(-((np.abs(b) - r - 0.8) / 0.6) ** 2) * (np.abs(a) < w))
        for k in (-1, 1):
            o = k * (r + 3.4)
            self.bolt(*((x, y + o) if flat else (x + o, y)), 1.5, 1.2, STEEL, 'slot')

    def label(self, t, cx, cy, size, turn=0.0, w=None, m=BLACK, ink=CREAM, pins=True, lost=False):
        """A small plate riveted on, never quite straight."""
        f = ImageFont.truetype(F, 400)
        f.set_variation_by_axes([600])
        gap = 0.09
        k = size / 400
        wide = (sum(f.getlength(c) for c in t) + gap * 400 * (len(t) - 1)) * k
        pad = 8.5 if pins else 4.5
        w, h = w or wide + 2 * pad, size * 1.42
        a = np.deg2rad(turn)
        u = (self.x - cx) * np.cos(a) - (self.y - cy) * np.sin(a)
        v = (self.x - cx) * np.sin(a) + (self.y - cy) * np.cos(a)
        d = np.maximum(np.abs(u) - w / 2, np.abs(v) - h / 2)
        base = float(np.median(self.H[np.abs(d) < 1.5])) if (np.abs(d) < 1.5).any() else 0
        self.extra = np.maximum(self.extra, 0.7 * np.exp(-(np.clip(d, 0, None) / 1.0) ** 2) * (d > -0.5))
        self.slab(d, base, base + 1.5, 0.9, m)
        self.paint(self.cover(np.abs(d + 1.5) - 0.32), ink, 0.75)
        up = 3
        im = Image.new('L', (int(w * S * up) + 8, int(h * S * up * 1.4) + 8))
        g = ImageFont.truetype(F, round(size * S * up))
        g.set_variation_by_axes([600])
        dr, x = ImageDraw.Draw(im), (im.width - wide * S * up) / 2
        for c in t:
            dr.text((x, im.height / 2), c, font=g, fill=255, anchor='lm')
            x += g.getlength(c) + gap * size * S * up
        im = im.rotate(turn, Image.BICUBIC, expand=True)
        im = im.resize((round(im.width / up), round(im.height / up)), Image.BOX)
        full = Image.new('L', (self.shape[1], self.shape[0]))
        full.paste(im, (round(cx * S - im.width / 2), round(cy * S - im.height / 2)))
        self.paint(np.asarray(full, np.float32) / 255, ink, 0.95)
        self.keepink = np.maximum(self.keepink, self.cover(d))
        if pins:
            for i, q in enumerate((-1, 1)):
                px, py = cx + q * (w / 2 - 4) * np.cos(a), cy - q * (w / 2 - 4) * np.sin(a)
                if lost and i:
                    self.slab(self.circle(px, py, 1.3), base + 1.5, base - 1, 0.6, HOLE)
                else:
                    self.bolt(px, py, 1.6, 1.4, STEEL, 'slot')

    def bow(self, x, y, n):
        """A guard bow seen from the front, its feet screwed down."""
        b = float(np.median(self.H[np.abs(self.circle(x, y, 1.5)) < 1]))
        for o in (-n, n):
            self.slab(self.circle(x, y + o, 2.7), b, b + 1.4, 0.8, IRON)
        d, _ = self.path([(x, y - n), (x, y + n)])
        arch = 8.5 * np.sqrt(np.clip(1 - ((self.y - y) / (n + 1.6)) ** 2, 0, 1))
        self.lay(self.cover(d - 1.5), b + 1 + arch + np.sqrt(np.clip(2.2 - d * d, 0, None)), STEEL)

    def sheen(self, a, b):
        """The window behind you, faint in the glass."""
        self.col += (0.05 * ramp(-np.maximum(a, -b), 0, 3) * ramp(-self.y, -self.h * 0.75, 0))[..., None]

    def word(self, t, x, y, size, a):
        g = ImageFont.truetype(F, round(size * S * 3))
        g.set_variation_by_axes([500])
        im = Image.new('L', (self.shape[1] * 3, self.shape[0] * 3))
        ImageDraw.Draw(im).text((x * S * 3, y * S * 3), t, font=g, fill=255, anchor='mm')
        m = np.asarray(im.resize((self.shape[1], self.shape[0]), Image.BOX), np.float32) / 255
        self.paint(m, CREAM, a)
        self.keepink = np.maximum(self.keepink, m)

    def toggle(self, x, y, up=True, k=1.0):
        """A heavy tumbler switch."""
        b = float(np.median(self.H[np.abs(self.circle(x, y, 5 * k)) < 1]))
        self.slab(self.circle(x, y, 6.6 * k), b, b + 1.4, 0.8, IRON)
        a = np.arctan2(self.y - y, self.x - x)
        q = np.hypot(self.x - x, self.y - y) * np.cos((a % (np.pi / 3)) - np.pi / 6)
        self.slab(q - 4.5 * k, b + 1.4, b + 3.2, 0.9, STEEL)
        self.slab(self.circle(x, y, 2.9 * k), b + 3.2, b + 1.2, 0.8, HOLE)
        s, n = -1 if up else 1, 9.4 * k
        t = np.clip((self.y - y) * s / n, 0, 1)
        d = np.hypot(self.x - x, self.y - y - s * n * t)
        r = (1.5 + 1.35 * ease(t)) * k
        self.lay(self.cover(d - r), b + 3 + 5.5 * t + np.sqrt(np.clip(r * r - d * d, 0, None)), BRIGHT)

    def cap(self, x, y, k=1.0):
        """The red cap, shut over a switch nobody may touch by accident."""
        b = float(np.median(self.H[np.abs(self.circle(x, y, 5 * k)) < 1]))
        self.slab(self.rect(x - 7.2 * k, y - 11 * k, x + 7.2 * k, y + 10 * k, 1), b, b + 1.2, 0.8, IRON)
        self.slab(self.rect(x - 5.6 * k, y - 8 * k, x + 5.6 * k, y + 9.5 * k, 2.2), b + 1.2, b + 8, 2.6, RED)
        self.hold = np.maximum(self.hold, 0.75 * self.cover(self.rect(x - 7 * k, y - 8 * k, x + 7 * k, y + 10 * k)))
        self.H += 1.2 * np.cos((self.y - y) * np.pi / 1.5) * self.cover(self.rect(x - 3.6 * k, y + 3 * k, x + 3.6 * k, y + 8 * k))
        self.tube([(x - 6 * k, y - 9 * k), (x + 6 * k, y - 9 * k)], 1.7, b + 2.4, STEEL)

    def bank(self, x, y, step, what, n=9.5, k=1.0):
        """Switches side by side with a bow between each two: u(p), d(own), c(apped)."""
        for i, c in enumerate(what):
            self.cap(x + i * step, y, k) if c == 'c' else self.toggle(x + i * step, y, c == 'u', k)
        for i in range(len(what) + 1):
            self.bow(x + (i - 0.5) * step, y, n)

    def knob(self, x, y, r=8.5, turn=-0.6):
        b = float(np.median(self.H[np.abs(self.circle(x, y, r + 1)) < 1]))
        d, a = np.hypot(self.x - x, self.y - y), np.arctan2(self.y - y, self.x - x)
        self.slab(d - r - 2.2, b, b + 1.0, 0.8, IRON)
        for i in range(11):
            t = np.pi * (0.8 + 1.4 * i / 10)
            p = (x + np.cos(t) * (r + 4.6), y + np.sin(t) * (r + 4.6)), (x + np.cos(t) * (r + 6.6), y + np.sin(t) * (r + 6.6))
            m = self.cover(self.path(p)[0] - 0.4)
            self.paint(m, CREAM, 0.8)
            self.keepink = np.maximum(self.keepink, m)
        self.slab(d - r - 0.55 * np.cos(a * 12), b + 1, b + 6, 1.8, BAKE)
        self.slab(d - r * 0.66, b + 6, b + 7.6, 1.4, BAKE)
        p = (x, y), (x + np.cos(turn - np.pi / 2) * r * 0.9, y + np.sin(turn - np.pi / 2) * r * 0.9)
        self.paint(self.cover(self.path([p[0], p[1]])[0] - 0.7), CREAM, 0.95)

    def dial(self, x, y, r, at=0.3):
        """A small dead gauge."""
        b = float(np.median(self.H[np.abs(self.circle(x, y, r + 1)) < 1]))
        d = np.hypot(self.x - x, self.y - y)
        self.slab(d - r, b, b + 3.4, 1.6, IRON)
        self.slab(d - r + 2.4, b + 3.4, b + 0.4, 1.0, FACE)
        for i in range(11):
            t = np.pi * (0.75 + 1.5 * i / 10)
            n = r - 5.6 if i % 5 == 0 else r - 4.6
            p = (x + np.cos(t) * n, y + np.sin(t) * n), (x + np.cos(t) * (r - 3.2), y + np.sin(t) * (r - 3.2))
            self.paint(self.cover(self.path(p)[0] - 0.35), 0xb03a26 if i > 8 else CREAM, 0.85)
        t = np.pi * (0.75 + 1.5 * at)
        self.paint(self.cover(self.path([(x - np.cos(t) * 2, y - np.sin(t) * 2), (x + np.cos(t) * (r - 5), y + np.sin(t) * (r - 5))])[0] - 0.5), CREAM, 0.95)
        self.slab(d - 1.4, b + 1, b + 2, 0.8, IRON)

    def slots(self, x0, y0, x1, y1, step=6.0, tall=2.7):
        """Louvres, each with a lip pressed out over it."""
        n = int((y1 - y0) / step)
        for i in range(n):
            y = y0 + (i + 0.5) * (y1 - y0) / n
            b = float(np.median(self.H[np.abs(self.rect(x0, y, x1, y + 1)) < 1]))
            self.H += 2.2 * np.exp(-((self.y - y + tall * 0.9) / 1.1) ** 2) * self.cover(np.maximum(x0 - self.x, self.x - x1))
            self.slab(self.rect(x0, y - tall / 2 + 0.6, x1, y + tall / 2 + 0.6, tall / 2), b, b - 7, 1.1, HOLE)

    def pane(self, x0, y0, x1, y1, z, screws=(), m=IRON, wide=8.5):
        """A glass in black gum, held by a screwed iron frame; x0.. is the glass itself."""
        o = self.rect(x0 - wide, y0 - wide, x1 + wide, y1 + wide, 2.0)
        self.extra = np.maximum(self.extra, 0.6 * np.exp(-(np.clip(o, 0, None) / 1.4) ** 2) * (o > 0))
        self.slab(o, z, z + 3.6, 1.7, m)
        self.slab(self.rect(x0 - 3.4, y0 - 3.4, x1 + 3.4, y1 + 3.4, 2.5), z + 3.6, z + 5.0, 1.5, GUM)
        self.slab(self.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, 1.5), z + 5.0, z - 4, 2.2, GUM)
        self.slab(self.rect(x0, y0, x1, y1, 1), z - 4, z - 4, 1, GLASS)
        for x, y in screws:
            self.bolt(x, y, 2.0, 1.2, STEEL, 'slot')

    # ---- light ----
    def render(self, wear=1.0, dirt=1.0, scratch=1.0, light=1.0):
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        g = lambda a, s: nd.gaussian_filter(a, s * S, mode=md)
        H = np.where(self.A > 0.02, self.H, 0)
        blot, fine, grit = self.fbm(38, 4), self.fbm(4, 3), self.fbm(1.2, 2)
        edge = np.clip(H - g(H, 1.2), 0, None) / 1.0 + 0.6 * np.clip(H - g(H, 3.0), 0, None) / 2.4
        sc = self.scratches(int(self.w * self.h / 420 * scratch))
        # Thick enamel does not rub thin: it lets go in flakes, first at edges.
        big, small = self.cells(6.5), self.cells(2.4)
        k = edge * (0.10 + 1.15 * ramp(blot, 0.36, 0.72)) * (1 - 0.85 * self.hold) + self.worn * (0.55 + 0.7 * fine)
        q = k * wear + 0.30 * (big - 0.5) + 0.22 * (small - 0.5) + 0.25 * (fine - 0.5)
        iron = ramp(q, 0.525, 0.565) * np.clip(self.chips * 1.2, 0, 1)
        near = nd.distance_transform_edt(iron < 0.5) / S if (iron > 0.5).any() else np.full(self.shape, 99.0)
        halo = ramp(-near, -(0.3 + 2.0 * np.clip(big * 0.7 + small * 0.6 - 0.35, 0, 1)), -0.2)
        primer = np.maximum(ramp(q, 0.455, 0.495), halo * (self.chips > 0.5)) * np.clip(self.chips * 1.2, 0, 1) * (1 - iron)
        gone = np.clip(iron + primer, 0, 1)
        rough = np.clip(self.dirt * 1.4 - 0.4, 0, 1)
        col = self.col * (1 + rough * (0.22 * (blot - 0.5) + 0.08 * (grit - 0.5)))[..., None]
        # Old enamel goes yellow and dull where the sun never reached it evenly.
        aged = ramp(self.fbm(26, 3), 0.45, 0.8) * rough * 0.22 * (self.metal < 0.3)
        col += (col * np.array([1.12, 0.98, 0.80], np.float32) - col) * aged[..., None]
        ink = self.ink[..., 3] * np.maximum(ramp(fine * 0.75 + grit * 0.35 - sc * 0.9 - self.worn * 0.6, 0.10, 0.26), 0.92 * self.keepink)
        col += (self.ink[..., :3] * (0.92 + 0.16 * grit[..., None]) - col) * ink[..., None]
        line = np.clip(sc * 1.1, 0, 1) * (self.chips > 0.5) * (1 - gone)
        col += (col * 1.22 + 0.02 - col) * line[..., None]
        red = hexc(0x672d1b) * (0.78 + 0.45 * fine[..., None])
        col += (red - col) * primer[..., None]
        rust = ramp(self.fbm(7, 4), 0.50, 0.66)
        bare = hexc(0x4b4742) * (0.7 + 0.5 * grit[..., None])
        bare += (hexc(0x6d6a64) - bare) * np.clip(self.worn * 1.2, 0, 0.8)[..., None]
        bare += (hexc(0x5a3420) - bare) * 0.65 * rust[..., None]
        col += (bare - col) * iron[..., None]
        metal = self.metal + (0.6 * (1 - 0.7 * rust) - self.metal) * iron
        metal = metal * (1 - primer)
        gloss = self.gloss + (0.45 - self.gloss) * iron
        gloss = gloss * (1 - 0.6 * primer)
        H = H - 0.6 * g(gone, 0.3) * (self.chips > 0.3) - 0.2 * iron + rough * (0.05 * (grit - 0.5) * (1 - metal) + 0.10 * (fine - 0.5))
        far = np.clip(g(H, 7) - H, 0, None) / 9 + np.clip(g(H, 2) - H, 0, None) / 3.0
        ao = np.exp(-1.3 * far) * (1 - self.extra * 0.6)
        lx, ly, lz = -0.42, -0.72, 0.62
        shade = np.zeros(self.shape, np.float32)
        for i in range(1, 15):
            t = i * 0.8
            up = nd.shift(H, (-ly * t * S, -lx * t * S), order=1, mode='grid-wrap' if self.wrap else 'nearest')
            if self.wrap:
                up[:int(-ly * t * S)] = H[0]
            shade = np.maximum(shade, np.clip((up - H - t * lz * 1.05) / (0.5 + 0.12 * t), 0, 1))
        shade = g(shade, 0.35)
        # Soot in the corners, rust water below bare iron, grease where it was put.
        fall = lambda src, n: nd.uniform_filter1d(src, n * S, axis=0, origin=-(n * S // 2 - 1), mode='nearest')
        weep = np.clip(1.6 * fall(iron * (self.fbm(1.8, 2) > 0.56), 16), 0, 1) * rough
        run = fall(np.clip(edge - 0.35, 0, 1) * (self.fbm(2.2, 2) > 0.55), 22)
        muck = np.clip((1 - ao) * (0.55 + 0.9 * fine) + run * 0.9 * fine + 0.30 * ramp(blot, 0.55, 0.85), 0, 1) * self.dirt * dirt
        col = col * (1 - 0.60 * muck[..., None]) + hexc(0x2a251d) * 0.30 * muck[..., None]
        col += (hexc(0x5b3a22) - col) * 0.42 * (weep * (1 - gone))[..., None]
        rng = nd.gaussian_filter(self.rng.standard_normal(self.shape).astype(np.float32), (13 * S, 0.9 * S), mode=md)
        streak = ramp(rng / (rng.std() + 1e-6) + 1.4 * (blot - 0.5), 0.85, 2.3) * rough * (self.metal < 0.3)
        col = col * (1 - 0.40 * dirt * streak[..., None]) + hexc(0x2a251d) * 0.10 * streak[..., None]
        oil = np.clip(self.grease * (0.65 + 0.7 * fine) * dirt, 0, 1) * np.clip(self.dirt * 1.5, 0, 1)
        col += (hexc(0x17130e) - col) * 0.72 * oil[..., None]
        gloss = gloss + (0.55 - gloss) * 0.6 * oil
        gy, gx = np.gradient(H, 1 / S)
        n = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * n, -gy * n, n
        dif = np.clip(nx * lx + ny * ly + nz * lz, 0, 1)
        hx, hy, hz = lx, ly, lz + 1
        hl = np.sqrt(hx * hx + hy * hy + hz * hz)
        nh = np.clip((nx * hx + ny * hy + nz * hz) / hl, 0, 1)
        p = 6 + 80 * gloss ** 2
        spec = nh ** p * (0.05 + gloss * 0.72) * (1 - 0.75 * muck)
        sky = 0.5 - 0.5 * ny
        env = ramp(sky, 0.35, 0.95)
        lit = 1 - shade * 0.84
        out = col * ((0.34 + 0.26 * sky) * ao + 1.02 * dif * lit * (0.35 + 0.65 * ao))[..., None] * (1 - 0.35 * metal[..., None])
        tint = 0.35 + (col - 0.35) * 0.8
        cool = np.array([0.95, 1.0, 1.02], np.float32)
        out += (spec * lit)[..., None] * (cool + (tint * 1.6 - 1) * metal[..., None]) * 0.72
        out += (metal * (0.10 + 0.55 * env) * ao * (0.35 + 0.65 * lit))[..., None] * tint * 0.75
        out = np.clip(out * light, 0, 1.4)
        out = out / (1 + 0.18 * out) * 1.10
        return np.clip(out, 0, 1), self.A.copy()


def lamp(s, x, y, k=1.0):
    """A watch lamp in its cage, standing on a ledge at y."""
    amber = Mat(0x9a6526, 0.0, 0.85, 0.0, dirt=0.5)
    s.slab(s.rect(x - 16 * k, y - 5 * k, x + 16 * k, y + 3, 1.2), 8, 15, 1.8, IRON)
    s.slab(s.rect(x - 11 * k, y - 9.5 * k, x + 11 * k, y - 4 * k, 1), 10, 19, 5.0, IRON)
    d = np.maximum(s.rect(x - 8 * k, y - 34 * k, x + 8 * k, y, 8 * k), s.y - y + 9 * k)
    top = np.clip((y - 26 * k) - s.y, 0, None)
    s.lay(s.cover(d), 9 + np.sqrt(np.clip((8.2 * k) ** 2 - (s.x - x) ** 2 - top ** 2, 0, None)), amber)
    for q in (-26, -17):
        c, _ = s.path([(x - 11.4 * k, y + q * k), (x + 11.4 * k, y + q * k)])
        s.lay(s.cover(c - 1.0), 21 + np.sqrt(np.clip(1.1 - c * c, 0, None)) - 0.05 * (s.x - x) ** 2 / k, IRON)
    for o in (-11.2, 0.0, 11.2):
        p = s.bezier((x + o * k, y - 9 * k), (x + o * k, y - 30 * k), (x + o * 1.0 * k, y - 38 * k), (x, y - 38.5 * k), 14)
        c, _ = s.path(p)
        s.lay(s.cover(c - 1.15), 22 + np.sqrt(np.clip(1.4 - c * c, 0, None)) - (3.0 if o else 0), IRON)
    s.slab(s.circle(x, y - 38.2 * k, 2.4), 18, 23, 1.5, IRON)
    for o in (-13.3, 13.3):
        s.bolt(x + o * k, y - 1.2, 1.5, 1.1, STEEL)


RUN = LIP - 2.5  # where the conduit lies, on the edge of the deck


def slung(x0, x1, y, step=80, first=40):
    return [(x, y - 6.4 + 1.5 * (0.5 - 0.5 * np.cos((x - first) / step * 2 * np.pi))) for x in np.arange(x0, x1 + 1, 5.0)]


def pipe(s, x0, x1, step=80, first=40):
    """The conduit clamped along the edge of the deck, a thinner lead slung over it."""
    y = RUN
    s.tube(slung(x0, x1, y, step, first), 2.0, 11, GUM)
    s.hose([(x0, y), (x1, y)], 4.9, 11)
    x = first
    while x < x1:
        if x > x0:
            s.slab(s.rect(x - 4.2, y - 9.4, x + 4.2, LIP + 6.6, 1), 15, 18, 1.5, ENAMEL)
            a = np.abs(s.x - x)
            s.H += 2.2 * np.exp(-((s.y - y) / 4.0) ** 2) * (a < 4.0) + 1.0 * np.exp(-((s.y - y + 6.4) / 1.8) ** 2) * (a < 4.0)
            s.bolt(x, LIP + 4.5, 1.5, 1.1, STEEL, 'slot')
        x += step


def gland(s, x0, x1, y, r=7.4, z=12):
    """A screwed iron collar round the conduit."""
    s.slab(s.rect(x0, y - r, x1, y + r, 1.8), z, z + 9, 3.0, IRON)
    m = (x0 + x1) / 2
    s.groove(np.maximum(np.abs(s.x - m), np.abs(s.y - y) - r + 1), 0.6, 1.6)
    for o in (-r * 0.45, r * 0.45):
        s.H += 0.9 * s.cover(np.maximum(np.abs(s.y - y - o) - 0.5, np.maximum(x0 + 1 - s.x, s.x - x1 + 1)))


def deck(w, seed, wrap=False, left=False, right=False):
    s = Cab(w, DECK + LIP, seed, wrap)
    s.slab(s.rect(-50, LIP, w + 50, DECK + LIP + 60), 0, 14, 3.4, ENAMEL)
    x0, x1 = (14 if left else -60), (w - 15 if right else w + 60)
    s.slab(s.rect(x0 - 8, LIP + 18, x1 + 8, DECK + LIP - 1.5, 2), 14, 17.5, 1.8, IRON)
    s.slab(s.rect(x0 - 2.5, LIP + 22.5, x1 + 2.5, DECK + LIP - 5.5, 2), 17.5, 5, 3.0, BLACK)
    s.slab(s.rect(x0, LIP + 25, x1, DECK + LIP - 8, 1), 5, 5, 1, GLASS)
    return s


def build():
    kit = Kit('russia', OUT, map_size=(MW, MH), map_glass=(18, 68, 230, 280), map_keys=(8, 11, 215, 39),
              card_size=(CW, CH), card_glass=(52, 44, 456, 178), lip=(LIP,), well=(14, 25, 15, 152),
              pod_size=(PW, PH), pod_power=(20, 11, 194, 55), pod_money=(218, 24, 412, 58), pod_supply=(438, 11, 616, 55),
              meter='needle', scan=(0,), text=0xf0eee2, dim=0xb8c4ba, line=0x56665f, gold=0xffc93f, glass=0x0a0d0c)

    # ---- the map set: the keys' box welded on later, a lamp in its cage on the ledge ----
    s = Cab(MW, MH, 21)
    lamp(s, 241.5, 48)
    s.slab(s.rect(-40, 47, MW - 2, MH + 40, 2.5), 0, 18, 3.6, ENAMEL)
    s.slab(s.rect(-40, 3.5, 221, 54, 2.0), 0, 21, 3.2, OLDER)
    s.weld([(-10, 54.5), (222, 54.5), (222.5, 47)], 2.4)
    s.pane(18, 68, 230, 280, 18, [(13.5, 63.5), (234.5, 63.5), (124, 63.6), (234.5, 174), (234.5, 284.5), (13.5, 284.5)])
    s.slab(s.rect(5, 8, 218, 42, 1.5), 21, 15, 2.2, IRON)
    s.row(20, 47.4, 212, 47.4, 24, r=2.4, z=2.0)
    s.row(259.2, 56, 259.2, 286, 23, r=2.6)
    s.hose([(246.4, 48), (246.4, 106)], 4.0, 16)
    s.slab(s.rect(240, 102, 253, 114, 2), 18, 25, 3.0, IRON)
    s.clamp(246.4, 72, 4.0, 16, flat=False)
    s.label('КАРТА', 246.6, 160, 10.5, turn=87)
    s.slab(s.poly([(240.5, 199), (254.5, 198), (254.5, 227), (241, 229)], 0.5), 18, 20, 0.8, OLDER)
    s.weld([(240.5, 199), (254.5, 198), (254.5, 227), (241, 229), (240.5, 199)], 1.7, 1.3)
    s.knob(247, 256, 6.2, 0.7)
    s.rub(4, 5, 26, 5, 0.5)
    s.rub(221, 6, 12, 9, 0.6)
    s.rub(261, 48, 10, 10, 0.5)
    s.rub(259, 226, 7, 22, 0.35)
    s.drip(246.4, 115, 24, 2.4, 0.9)
    s.smear(247, 256, 13, 12, 0.5)
    s.drip(259, 144, 34, 1.4, 0.6)
    s.smear(110, 54, 100, 5, 0.35)
    kit.save('map', s)

    s = Cab(56, 200, 22)
    s.tube(s.bezier((-4, 44), (18, 44), (20, 50), (20, 84)) + [[20, 210]], 2.6, 4, GUM)
    s.hose(s.bezier((-4, 22), (36, 22), (38, 30), (38, 70)) + [[38, 210]], 5.2, 6)
    s.slab(s.rect(-6, 13.5, 11, 30.5, 1.5), 8, 17, 3.0, IRON)
    s.slab(s.rect(30, 50, 46, 60, 1.5), 10, 18, 3.0, IRON)
    kit.save('lead', s)

    # ---- the deck ----
    s = deck(480, 11, wrap=True)
    pipe(s, -20, 500)
    for i in range(30):
        s.rivet(8 + i * 16, LIP + 9.6, 2.8, 2.5, 0.7 if i in (4, 5, 13, 21, 22, 27) else 0)
    s.weld([(240, LIP + 1), (240, LIP + 17)], 1.8, 1.2)
    for x in (72, 200, 312, 424):
        s.drip(x, LIP + 12, 18, 1.5, 0.6)
    s.rub(330, LIP + 1, 40, 4, 0.4)
    s.rub(110, LIP + 1, 22, 4, 0.32)
    kit.save('deck', s)

    s = deck(176, 13, left=True)
    pipe(s, 40, 200, first=200)
    s.slab(s.rect(12, 5, 56, LIP + 15, 1.5), 3, 21, 3.0, NEWER)
    s.slab(s.rect(17, 10, 51, LIP + 10, 1.5), 21, 23, 1.2, NEWER)
    for x, y in ((20.5, 13.5), (47.5, 13.5), (20.5, LIP + 6.5), (47.5, LIP + 6.5)):
        s.bolt(x, y, 1.9, 1.3, STEEL, 'slot')
    gland(s, 55, 64, RUN)
    s.slab(s.rect(88, 1.5, 168, LIP + 16, 1.5), 3, 22, 3.2, OLDER)
    s.bank(103, 16, 24, 'udc', 9, 0.92)
    s.label('ПРИКАЗЫ', 126, LIP + 8.6, 8.8, turn=-1.8, m=BLACK, lost=True)
    s.rivet(70, LIP + 9.6, 2.8)
    s.rivet(80, LIP + 9.6, 2.8, bare=0.7)
    s.drip(34, LIP + 13, 8, 2, 0.7)
    s.rub(128, 3, 30, 4, 0.5)
    s.rub(14, 7, 8, 8, 0.4)
    kit.save('deck_l', s)

    s = deck(176, 14, right=True)
    pipe(s, 3, 200, step=200, first=154)
    gland(s, 0.5, 10, RUN)
    s.dial(44, LIP - 1, 14.5, 0.36)
    for x in (18, 70):
        s.rivet(x, LIP + 9.6, 2.8)
    s.rivet(144, LIP + 9.6, 2.8, bare=0.7)
    s.rivet(165, LIP + 9.6, 2.8)
    # The supply switch: its plate, and under it the seat of the key that folds the console.
    box = s.rect(74.5, 3.6, 137, LIP + 17.4, 1.5)
    s.slab(box, 6, 23, 3.0, ENAMEL)
    s.hazard(s.rect(78, 6.8, 133.5, LIP - 0.8, 0.6), w=5.4)
    s.label('ПИТАНИЕ', 105.7, 16, 8.6, turn=1.2, pins=False)
    s.slab(s.rect(81, LIP + 1.4, 119, LIP + 16.4, 1.5), 23, 19, 1.4, IRON)
    for y in (LIP + 4.4, LIP + 13):
        s.bolt(126.5, y, 1.7, 1.2, STEEL, 'slot')
    s.smear(100, LIP + 17, 18, 4, 0.5)
    kit.save('deck_r', s)

    # ---- the machine's card: a grille at its side, the end block lower than the rest ----
    s = Cab(CW, CH, 31)
    s.slab(s.rect(12, 28, 80, CH + 40, 2), 0, 16, 3.2, NEWER)
    s.slab(s.rect(42, 6, CW + 40, CH + 40, 2.0), 0, 20, 3.4, ENAMEL)
    s.weld([(41.5, 27), (41.5, CH + 9)], 2.2)
    s.pane(52, 44, 456, 178, 20, [(47.6, 39.6), (460.5, 39.6), (47.6, 182.4), (460.5, 182.4), (254, 39.7), (254, 182.3)])
    # The conduit comes over from the deck and goes in at the side.
    y = RUN + CH - DECK - LIP
    s.tube(slung(6, 41, y, 200, 172), 2.0, 11, GUM)
    s.hose([(6, y), (42, y)], 4.9, 11)
    gland(s, 5, 15, y)
    gland(s, 33.5, 43, y, 8.2)
    s.slab(s.rect(16, 46, 38, 141, 1.5), 16, 17.5, 1.0, NEWER)
    s.slots(19, 52, 35, 135, 7.0, 3.0)
    for x, y in ((18.5, 48.8), (35.5, 48.8), (18.5, 138.4), (35.5, 138.4)):
        s.bolt(x, y, 1.4, 1.0, STEEL, 'slot')
    s.toggle(27, 160, True, 1.0)
    s.bow(16.8, 160, 9)
    s.bow(37.2, 160, 9)
    s.label('МАШИНА', 104, 20.6, 10.5, turn=1.3)
    s.row(158, 14, 360, 14, 22.5, r=2.8)
    s.bank(390, 21.5, 26, 'ud', 9)
    s.knob(443, 21, 7.4, -0.5)
    s.rub(46, 8, 14, 7, 0.55)
    s.rub(14, 40, 6, 12, 0.4)
    s.rub(26, 158, 14, 16, 0.3)
    s.smear(27, 120, 12, 26, 0.45)
    s.drip(24, 131, 30, 2.2, 0.7)
    kit.save('card', s)
    s = Cab(14, CH, 32)
    s.slab(s.rect(-40, 6, 12, CH + 40, 2.0), 0, 20, 3.4, ENAMEL)
    s.row(5, 16, 5, 184, 24, r=2.6)
    kit.save('end', s)

    # ---- the instruments: two round dials in iron rings, a window for figures by each ----
    s = Cab(PW, PH, 41)
    ay = 51.0
    s.slab(s.rect(92, 12, 206, PH + 30, 2), 2, 18, 3.0, ENAMEL)
    s.slab(s.rect(510, 17, 630, PH + 30, 2), 2, 18, 3.0, NEWER)
    s.slab(s.rect(626, 34, 638, PH + 30, 1.5), 2, 14, 3.0, IRON)
    s.slab(s.rect(204, 8, 426, PH + 30, 2), 2, 22, 3.2, OLDER)
    s.weld([(205, 12), (205, PH)], 1.7, 1.2)
    for ax, x1, m, unit in ((60, 194, ENAMEL, 'кВт'), (478, 616, NEWER, 'тонн')):
        s.slab(np.minimum(s.circle(ax, ay, 49.5), s.rect(ax - 49.5, ay, ax + 49.5, PH + 30, 2)), 2, 22, 3.4, m)
        s.pane(ax + 40, 14, x1, 52, 18, [(x1 + 2.6, 11.6), (x1 + 2.6, 54.4)], wide=5.2)
        s.slab(s.circle(ax, ay, 41.9), 20, 26, 1.2, IRON)
        s.slab(s.circle(ax, ay, 40.5), 26, 17, 1.2, BLACK)
        s.slab(s.circle(ax, ay, 39.4), 17, 17, 1, FACE)
        d, a = np.hypot(s.x - ax, s.y - ay), np.arctan2(ay - s.y, s.x - ax)
        s.paint(s.cover(np.abs(d - 38.8) - 0.3) * (a > -0.03) * (a < 3.17), CREAM, 0.5)
        s.word(unit, ax, ay + 13, 8.5, 0.7)
        s.sheen(d - 38, s.circle(ax + 9, ay + 13, 42))
        for q in (0.79, 2.36, 3.93, 5.5):
            s.bolt(ax + np.cos(q) * 45.6, ay + np.sin(q) * 45.6, 1.5, 1.1, STEEL, 'slot')
        s.row(ax + 56, 68, x1 - 4, 68, 16, r=2.5)
    s.pane(218, 24, 412, 58, 22, [(212.4, 18.6), (417.6, 18.6), (212.4, 63.4), (417.6, 63.4)], wide=8)
    s.label('РЕСУРСЫ', 315, 73.8, 10, turn=0.8)
    s.rub(300, 9, 60, 3, 0.35)
    s.drip(230, 66, 14, 2, 0.6)
    s.drip(404, 66, 14, 1.6, 0.5)
    s.rub(30, 14, 22, 16, 0.3)
    kit.save('pod', s)

    # ---- powers ----
    for name in ('mount', 'mount_sw', 'rail'):
        s = Cab(112, 62, 51 + len(name))
        s.slab(s.rect(92, -20, 140, 90, 0), 0, 9, 2.6, NEWER)
        if name == 'rail':
            s.hose([(106, -10), (106, 80)], 3.8, 8)
            s.clamp(104, 31, 4.0, 8, flat=False)
            kit.save(name, s)
            continue
        sw = name == 'mount_sw'
        for y in (15, 47):
            s.slab(s.rect(0.3, y - 6, 9, y + 6, 1.5), 0, 13, 3.5, IRON)
            s.groove(np.maximum(np.abs(s.y - y), s.x - 4), 0.6, 2.0)
        s.slab(s.rect(1.4, 0.2, 100.8, 61.8, 1.2), 2, 18, 1.8, ENAMEL)
        s.hose([(106, -10), (106, 80)], 3.8, 8)
        o = s.rect(8.2, 6.2, 97.8, 55.8, 1.5)
        s.slab(o, 18, 19.6, 1.0, IRON)
        if sw:
            s.hazard(np.maximum(o - 3.4, -s.rect(9, 7, 97, 55, 1)), w=5)
        s.slab(s.rect(9.2, 7.2, 96.8, 54.8, 1.0), 19.6, 12, 1.2, GUM)
        s.slab(s.rect(10, 8, 96, 54, 1), 12, 12, 1, GLASS)
        kit.save(name, s, wear=0.5, dirt=0.75)
    s = Cab(112, 12, 52)
    s.slab(s.rect(90, 5, 150, 40, 1.5), 0, 9, 2.6, NEWER)
    s.slab(s.rect(100, 0.8, 111.5, 40, 1.5), 4, 14, 3.0, IRON)
    kit.save('rack', s)

    # ---- rims round pictures ----
    for name, z0, z1, m in (('rim', 0, 5.0, IRON), ('rim_on', 0, 5.5, YELLOW), ('rim_in', 3, -1.5, IRON)):
        w, h = 164, 134
        s = Cab(w, h, 61)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 2), z0, z1, 2.6 if z1 < 0 else 1.6, m)
        s.slab(s.rect(3.8, 3.8, w - 3.8, h - 3.8, 1), z1, z1 - 3.5, 1.4, IRON)
        rgb, a = s.render(wear=0.32 if m is YELLOW else 0.6, dirt=0.7, light=1.2 if z1 > 0 else 0.92)
        hole = 1 - np.clip(s.rect(4.4, 4.4, w - 4.4, h - 4.4, 1.0) * S + 0.5, 0, 1)
        d = np.minimum(np.minimum(s.x - 4.4, w - 4.4 - s.x) * 1.4, np.minimum((s.y - 4.4) * (0.8 if z1 > 0 else 0.4), (h - 4.4 - s.y) * 2))
        dim = 0.62 * np.exp(-np.clip(d, 0, None) / 1.8)
        kit.keep(name, rgb * (1 - hole[..., None]), a * (1 - hole) + dim * hole)

    # ---- buttons and keys of Bakelite, blank hatches ----
    for name, z in (('btn', 9.0), ('btn_in', -3.0)):
        w, h = 116, 72
        s = Cab(w, h, 81)
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 3), 0, 0.6, 1, HOLE)
        up = s.rect(2, 2, w - 2, h - 2, 4)
        s.slab(up, 0, z, 4.6, BAKE)
        if z > 0:
            s.H -= nd.gaussian_filter(1.8 * ease(-(up + 5) / 13), 4 * S)
        kit.save(name, s, dirt=0.8, light=1.45 if z > 0 else 0.8)
    for name in ('blank', 'blank_b'):
        w, h = 116, 72
        s = Cab(w, h, 87 + len(name))
        s.slab(s.rect(0.6, 0.6, w - .6, h - .6, 1.5), 0, 3.4, 1.4, SOOTY)
        if name == 'blank':
            s.slots(16, 14.5, w - 16, h - 14.5, 7.0, 3.0)
        else:
            s.slab(s.rect(13, 12, w - 13, h - 12, 3), 3.4, 5.4, 2.0, SOOTY)
        for x in (6.8, w - 6.8):
            for y in (6.8, h - 6.8):
                s.rivet(x, y, 2.4, 2.0, 0.5 if (x < 9) == (y < 9) else 0)
        kit.save(name, s, light=0.82, dirt=1.2, wear=0.7)
    for name, z in (('key', 6.0), ('key_in', -2.0)):
        w, h = 170, 34
        s = Cab(w, h, 82)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 2.5), 0, 0.5, 1, HOLE)
        s.slab(s.rect(1.8, 1.8, w - 1.8, h - 1.8, 2.5), 0, z, 3.0, BAKE)
        kit.save(name, s, dirt=0.7, light=1.4 if z > 0 else 0.8)

    w, h = 760, 40
    s = Cab(w, h, 71)
    s.slab(s.rect(1, 1, w - 1, h - 1, 2), 0, 11, 2.6, ENAMEL)
    s.slab(s.rect(7, 7, w - 7, h - 7.5, 2), 11, 5, 2.0, BLACK)
    s.slab(s.rect(9, 9, w - 9, h - 9.5, 1), 5, 5, 1, GLASS)
    kit.save('plate', s, wear=0.7)
    kit.pack()


build()
