# The United Kingdom console: python3 tools/skins/uk.py rust/desktop/assets/skins
# Bronze-green enamel over castings, teak, brass, leather and canvas.
# Needs numpy, scipy and pillow, and a face to engrave the plates with
# (National Park Bold, OFL; FL_ENGRAVE names the file).
import os
import sys

from kit import DECK, Kit
from steel import *

F = os.environ.get('FL_ENGRAVE', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'fonts/NationalPark-Bold.ttf'))
OUT = sys.argv[1]
ONLY = os.environ.get('FL_ONLY', '').split()
CREAM = 0xb5a878
LIP = 14
MAP_W, MAP_H, CARD_W, CARD_H, POD_W, POD_H = 258, 282, 466, 176, 640, 74
POWER, MONEY, SUPPLY = (18, 17, 196, 65), (220, 27, 420, 60), (444, 17, 622, 65)

kit = Kit('uk', OUT, lip=(LIP,), pod_size=(POD_W, POD_H), pod_power=POWER, pod_money=MONEY, pod_supply=SUPPLY,
          meter='needle', scan=(0,), text=0xf2ead4, dim=0xc9bd98, line=0x6a5f42, glass=0x0d0e0b, name=0x74c9c0)

FIELDS = ('metal', 'gloss', 'chips', 'dirt', 'umetal', 'tarn', 'brush', 'soft')


class M:
    """A material: its face, what shows where it is worn through, how it ages."""
    def __init__(self, col, metal=0.0, gloss=0.3, chips=0.0, dirt=1.0, under=0x8d8c80, umetal=0.0, tarn=0.0, brush=0.0, soft=0.0):
        self.col, self.under = hexc(col), hexc(under)
        self.metal, self.gloss, self.chips, self.dirt, self.umetal, self.tarn, self.brush, self.soft = metal, gloss, chips, dirt, umetal, tarn, brush, soft


ENAMEL = M(0x414a2a, 0, 0.84, 0.9, 0.7, 0x7d7a6a, 0.7, 0, 1.0)
SHADE = M(0x2b3120, 0, 0.7, 0.5, 0.8, 0x6a685c, 0.6, 0, 1.0)
RED = M(0x64231a, 0, 0.80, 0.9, 0.7, 0x7d7a6a, 0.7, 0, 1.0)
BRASS = M(0x9c7a3c, 0.92, 0.60, tarn=1.0)
PLATE = M(0xb4924c, 0.70, 0.42, tarn=0.45)
BRIGHT = M(0xe8ba55, 0.75, 0.75, tarn=0.1)
BRONZE = M(0x5e5038, 0.85, 0.48, tarn=0.9)
GUN = M(0x57554a, 0.85, 0.45, tarn=0.8)
TEAK = M(0x6d4a2c, 0, 0.36, 1, 0.7, 0xb79a72, soft=1)
EBON = M(0x2a211b, 0, 0.60, 0.25, 0.6, 0x5a4a3a)
CAP = M(0x3c2e23, 0, 0.62, 0.35, 0.5, 0x7a624c)
SUNK = M(0x1a130f, 0, 0.45, 0.1, 0.4, 0x3a2c22)
DIM = M(0x43392a, 0.6, 0.35, tarn=1.0)
BLACK = M(0x1e1f1b, 0, 0.45, 0.2, 0.5, 0x4a4a40)
LEATHER = M(0x46291a, 0, 0.36, 1, 0.9, 0x84603c, soft=1)
CANVAS = M(0x5f5c40, 0, 0.04, 1, 1.1, 0x99946f, soft=1)
FACE = M(0x161813, 0, 0.3, 0, 0.1)
GLASS = M(0x0d0e0b, 0, 0.3, 0, 0.15)
HOLE = M(0x050504, 0, 0.1)


def smin(a, b, k):
    """Two shapes run together with a fillet, as castings are."""
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


class Cast(Sheet):
    def __init__(self, w, h, seed=1, wrap=False):
        super().__init__(w, h, seed, wrap)
        self.under, self.even = np.zeros(self.shape + (3,), np.float32), 1.0
        self.coach = np.zeros(self.shape, np.float32)
        for k in ('umetal', 'tarn', 'brush', 'soft', 'turn'):
            setattr(self, k, np.zeros(self.shape, np.float32))

    def lay(self, cover, height, m, solid=True):
        c = cover[..., None]
        self.H += (height - self.H) * cover
        self.col += (m.col - self.col) * c
        self.under += (m.under - self.under) * c
        self.extra *= 1 - cover
        self.coach *= 1 - cover
        for k in FIELDS:
            a = getattr(self, k)
            a += (getattr(m, k) - a) * cover
        if solid:
            self.A = np.maximum(self.A, cover)

    def paint(self, mask, col, a=1.0):
        c = (mask * a)[..., None]
        self.col += (hexc(col) - self.col) * c

    def aniso(self, across, along, upright=False):
        s = (along * S, across * S) if upright else (across * S, along * S)
        n = nd.gaussian_filter(self.rng.standard_normal(self.shape).astype(np.float32), s, mode=('nearest', 'wrap') if self.wrap else 'nearest')
        return n / (n.std() + 1e-6)

    def teak(self, cover, height, upright=False):
        self.lay(cover, height, TEAK)
        n = lambda a, l: self.aniso(a, l, upright)
        grain = 0.5 * n(0.3, 22) + 0.45 * n(0.9, 45) + 0.5 * n(2.6, 70)
        pores = ramp(n(0.22, 2.0), 1.3, 2.6) * cover
        self.col *= (1 + cover * np.clip(0.21 * grain, -0.45, 0.5) - 0.3 * pores)[..., None]
        self.under *= (1 + cover * np.clip(0.11 * grain, -0.3, 0.3) - 0.35 * pores)[..., None]
        self.H -= 0.12 * pores

    def leather(self, cover, height, d):
        """`d` is the distance to its edge: burnished dark there."""
        self.lay(cover, height, LEATHER)
        self.col *= (1 + cover * (0.22 * (self.fbm(9, 3) - 0.5) - 0.45 * np.exp(-np.clip(-d, 0, None) / 0.9)))[..., None]
        self.H += cover * 0.28 * (self.fbm(1.6, 2) - 0.5)

    def canvas(self, cover, height):
        self.lay(cover, height, CANVAS)
        t = self.aniso(0.28, 2.4) + self.aniso(0.28, 2.4, True)
        self.col *= (1 + cover * (0.055 * t + 0.25 * (self.fbm(16, 3) - 0.5)))[..., None]
        self.H += cover * 0.07 * t

    def stitch(self, pts, every=3.4, ln=2.2, r=0.5, col=0x9c8c64):
        d, along = self.path(pts)
        t = np.abs((along / every) % 1 - 0.5) * every - ln / 2
        c = self.cover(np.maximum(d - r, t))
        self.H += c * 0.5
        self.paint(c, col)
        self.H -= 0.3 * np.exp(-(d / 1.0) ** 2)

    def screw(self, cx, cy, r=4.0, m=BRASS, turn=0.0, z=1.6):
        """A big slotted head sunk in its own seat."""
        d = self.circle(cx, cy, 0)
        base = float(np.median(self.H[d < r * 0.8])) if (d < r * 0.8).any() else 0
        on = self.A > 0.5
        self.H -= 0.9 * np.exp(-((d - r - 0.5) / 0.7) ** 2) * on
        self.extra = np.maximum(self.extra, 0.7 * np.exp(-((d - r - 0.4) / 0.6) ** 2) * on)
        run = np.exp(-((self.x - cx) / (r * 0.55)) ** 2) * ramp(self.y, cy + r * 0.6, cy + r + 0.5) * np.exp(-np.clip(self.y - cy - r, 0, None) / (r * 1.3)) * on
        self.col *= (1 - 0.42 * run)[..., None]
        self.lay(self.cover(d - r) * on, base - 0.3 + z * np.sin(np.clip((r - d) / (r * 0.55), 0, 1) * np.pi / 2), m)
        q = np.abs((self.x - cx) * np.sin(turn) - (self.y - cy) * np.cos(turn))
        self.lay(self.cover(np.maximum(q - max(0.55, r * 0.15), d - r * 0.93)) * on, base - 0.5, HOLE)

    def engrave(self, s, x, y, size, col=0x15130d, anchor='mm', spacing=0.08, deep=0.35, a=0.95):
        from PIL import Image, ImageDraw, ImageFont
        k = 3
        f = ImageFont.truetype(F, round(size * S * k))
        im = Image.new('L', (self.shape[1] * k, self.shape[0] * k))
        d = ImageDraw.Draw(im)
        wide = sum(f.getlength(c) + spacing * size * S * k for c in s) - spacing * size * S * k
        px = x * S * k - (wide / 2 if anchor[0] == 'm' else wide if anchor[0] == 'r' else 0)
        for c in s:
            d.text((px, y * S * k), c, font=f, fill=255, anchor='l' + anchor[1])
            px += f.getlength(c) + spacing * size * S * k
        c = np.asarray(im.resize((self.shape[1], self.shape[0]), Image.BOX), np.float32) / 255 * a
        self.H -= deep * c
        self.col += (hexc(col) - self.col) * c[..., None]
        for k in ('metal', 'tarn', 'chips'):
            getattr(self, k).__imul__(1 - c)
        self.gloss += (0.3 - self.gloss) * c

    def tag(self, x0, y0, x1, y1, lines, size, r=1.6, screws=True):
        """An engraved brass plate, its letters and border filled black."""
        z = float(np.median(self.H[(self.rect(x0, y0, x1, y1) < 0)]))
        d = self.rect(x0, y0, x1, y1, r)
        self.slab(d, z, z + 1.0, 0.7, PLATE)
        c = self.cover(np.abs(d + 1.9) - 0.28)
        self.paint(c, 0x15130d, 0.85)
        self.metal *= 1 - 0.8 * c
        n = len(lines)
        for i, s in enumerate(lines):
            self.engrave(s, (x0 + x1) / 2, (y0 + y1) / 2 + (i - (n - 1) / 2) * size * 1.12 + 0.2, size, deep=0.6)
        if screws:
            for x in (x0 + 4.6, x1 - 4.6):
                self.screw(x, (y0 + y1) / 2, 1.5, BRONZE, z=0.6)

    def touch(self, cx, cy, rx, ry, k=1.13):
        """Paint touched in later from another tin."""
        d = np.hypot((self.x - cx) / rx, (self.y - cy) / ry) - 1 + 0.5 * (self.fbm(9, 2) - 0.5)
        c = ramp(-d, -0.02, 0.10) * self.brush
        self.col *= (1 + c * (k - 1))[..., None]
        self.H += 0.10 * c

    def line(self, d, w=0.5, a=0.8):
        """The coach line: cream, drawn over the enamel with a long brush."""
        self.coach = np.maximum(self.coach, self.cover(np.abs(d) - w) * a)

    def grease(self, pts, w, a=0.85, thin=0.0):
        """Black grease crept along a line of points, wet in the middle."""
        d, along = self.path(pts)
        q = d / (w * (0.5 + self.fbm(8, 3)) * np.exp(-along * thin))
        c = np.clip(1.4 - q, 0, 1) ** 0.8 * a * (self.A > 0.5)
        c = np.maximum(c, 0.45 * a * np.exp(-(np.clip(q - 0.6, 0, None) / 1.2) ** 2) * (self.A > 0.5))
        self.col += (hexc(0x120e08) - self.col) * c[..., None]
        for k in ('metal', 'tarn', 'chips'):
            getattr(self, k).__imul__(1 - 0.8 * c)
        self.gloss += (0.7 - self.gloss) * c

    def scuff(self, x0, x1, y, n, a=0.8, tall=1.6):
        """Black rubber off boot soles: short, slanting, one over the other."""
        for _ in range(n):
            x, ln, up = self.rng.uniform(x0, x1), self.rng.uniform(5, 15), self.rng.uniform(-tall, tall)
            d = self.path([(x, y + up), (x + ln, y + up - self.rng.uniform(-0.6, 1.4))])[0]
            c = np.clip(1.2 - d / self.rng.uniform(0.6, 1.5), 0, 1) * ramp(self.fbm(3, 3), 0.3, 0.55) * a * (self.brush > 0.1)
            self.col += (hexc(0x15130f) - self.col) * c[..., None]
            self.gloss *= 1 - 0.6 * c

    def render(self, wear=1.0, dirt=1.0, light=1.0):
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        g = lambda a, s: nd.gaussian_filter(a, s * S, mode=md)
        H = np.where(self.A > 0.02, self.H, 0)
        blot, fine, grit = self.fbm(38, 4), self.fbm(5, 4), self.fbm(1.2, 2)
        blot = 0.5 + (blot - 0.5) * self.even
        # Coat on coat by hand: long streaks, and the skin of the casting under them.
        strokes = lambda up: 0.010 * self.aniso(0.4, 5, up) + 0.022 * self.aniso(1.3, 7, up)
        H = H + self.brush * (strokes(False) * (1 - self.turn) + strokes(True) * self.turn + 0.16 * self.aniso(5, 7))
        near = lambda s: 0.3 * g(H, s) + 0.7 * g(H, s) / np.maximum(g(self.A, s), 0.05)
        edge = np.clip(H - near(1.3), 0, None) / 0.9 + 0.7 * np.clip(H - near(3.2), 0, None) / 2.4
        k = np.minimum(edge, 1.1) * (0.10 + 0.72 * fine * (0.25 + 1.0 * ramp(blot, 0.45, 0.80))) + self.worn * (0.45 + 1.1 * fine) + 0.2 * (fine - 0.5)
        k = k * wear * (1 - self.soft)
        thin = ramp(k, 0.20, 0.52) * self.chips      # rubbed to an older, paler coat
        bare = ramp(k, 0.62, 0.74) * self.chips
        prim = ramp(k, 0.55, 0.63) * self.chips * (1 - bare) * self.brush
        col = self.col * (1 + 0.20 * (blot - 0.5) + 0.05 * (grit - 0.5))[..., None]
        old = col * 1.22 + (self.under - col) * 0.12
        col += (old - col) * (thin * 0.75)[..., None]
        col += (hexc(0x5d2f20) - col) * (prim * 0.75)[..., None]
        col += (self.under * (0.85 + 0.3 * grit[..., None]) - col) * bare[..., None]
        hand = self.soft * np.clip(0.9 * ramp(self.worn * (0.6 + 0.8 * blot), 0.08, 0.75) + 0.35 * ramp(edge, 0.3, 1.2), 0, 1)
        col += (self.under - col) * (hand * 0.8)[..., None]
        c = self.coach * (1 - 0.55 * bare) * (0.86 + 0.2 * (fine - 0.5))
        col += (hexc(CREAM) - col) * c[..., None]
        metal = self.metal + (self.umetal - self.metal) * bare
        gloss = self.gloss + (0.5 - self.gloss) * bare * 0.6
        H = H - self.brush * (0.22 * bare + 0.08 * prim)
        far = np.clip(g(H, 7) - H, 0, None) / 9 + np.clip(g(H, 2) - H, 0, None) / 3.0
        ao = np.exp(-1.2 * far) * (1 - self.extra * 0.6)
        lx, ly, lz = -0.42, -0.72, 0.62
        shade = np.zeros(self.shape, np.float32)
        for i in range(1, 15):
            t = i * 0.8
            up = nd.shift(H, (-ly * t * S, -lx * t * S), order=1, mode='grid-wrap' if self.wrap else 'nearest')
            if self.wrap:
                up[:int(-ly * t * S)] = H[0]
            shade = np.maximum(shade, np.clip((up - H - t * lz * 1.05) / (0.5 + 0.14 * t), 0, 1))
        shade = g(shade, 0.4)
        # Brass goes brown where no cloth reaches it.
        t = np.clip((1 - ao) * 2.2 + 0.85 * ramp(blot * 0.6 + fine * 0.5, 0.42, 0.78) - 0.45 * edge - 1.4 * self.worn, 0, 1) * self.tarn
        col = col * (1 - 0.58 * t[..., None]) + hexc(0x3a2a14) * 0.30 * t[..., None]
        gloss = gloss * (1 - 0.35 * t)
        muck = np.clip((1 - ao) * (0.5 + fine) - 0.05, 0, 1) * self.dirt * dirt
        col = col * (1 - 0.62 * muck[..., None]) + hexc(0x33291b) * 0.25 * muck[..., None]
        dust = np.clip((1 - ao) * 1.3 - 0.2, 0, 1) * ramp(self.fbm(14, 4), 0.48, 0.75) * self.dirt * dirt
        col += (hexc(0x9c8c6a) - col) * 0.22 * dust[..., None]
        gy, gx = np.gradient(H, 1 / S)
        n = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * n, -gy * n, n
        dif = np.clip(nx * lx + ny * ly + nz * lz, 0, 1)
        hl = np.sqrt(lx * lx + ly * ly + (lz + 1) ** 2)
        nh = np.clip((nx * lx + ny * ly + nz * (lz + 1)) / hl, 0, 1)
        spec = nh ** (8 + 90 * gloss ** 2) * (0.04 + gloss * 0.6) * (1 - 0.7 * muck)
        # What the gloss mirrors: a strip of daylight overhead, a paler wall to the left.
        up, left = -2 * nz * ny, -2 * nz * nx
        env = 0.10 + 0.30 * ramp(up, -0.25, 0.9) + 0.85 * ramp(up, 0.50, 0.62) * (1 - ramp(up, 0.80, 0.92)) + 0.25 * ramp(left, 0.40, 0.7) * (1 - ramp(left, 0.85, 1))
        lit = 1 - shade * 0.80
        sky = 0.5 - 0.5 * ny
        out = col * ((0.36 + 0.26 * sky) * ao + 1.02 * dif * lit * (0.35 + 0.65 * ao))[..., None] * (1 - 0.45 * metal[..., None])
        tint = col * 1.7
        m3 = metal[..., None]
        out += (spec * lit)[..., None] * (1 + (tint - 1) * m3) * 0.62
        out += ((1 - metal) * gloss ** 2 * 0.30 * np.clip(env - 0.12, 0, 1) * ao * (0.35 + 0.65 * lit))[..., None] * hexc(0xfff6e0)
        out += (metal * env * (0.35 + gloss) * ao * (0.35 + 0.65 * lit))[..., None] * tint * 0.72
        calm = (0.4 + (ramp(self.fbm(70, 2), 0.42, 0.72) - 0.4) * self.even) * self.brush * lit * ao * (1 - bare)
        out += (0.050 * calm)[..., None] * hexc(0xf4f2dc)
        out = np.clip(out * light, 0, 1.4)
        out = out / (1 + 0.18 * out) * 1.10
        return np.clip(out, 0, 1), self.A.copy()


def window(s, x0, y0, x1, y1, z, r=5, b=3.2, m=BRASS, deep=6):
    """A dark glass behind a half-round brass bezel; x0.. is the glass."""
    d = s.rect(x0, y0, x1, y1, r)
    port(s, d, z, b, m, deep)


def port(s, d, z, b=3.2, m=BRASS, deep=6):
    s.groove(d - b - 0.8, 0.8, 1.0)
    t = np.clip(-(d - b) / b, 0, 1)
    s.lay(s.cover(d - b), z + 0.4 + 0.55 * b * np.sin(t * np.pi * 0.78), m)
    s.slab(d, z + 1, z - deep, 2.6, BLACK)
    s.slab(d + 1.8, z - deep, z - deep, 1, GLASS)


def want(*names):
    return not ONLY or any(n in ONLY for n in names)


def the_map():
    W, H = MAP_W, MAP_H
    s = Cast(W, H, 21)
    body = s.rect(-80, 5, W - 8, H + 80, 40)
    for y in (92, 262):
        body = smin(body, s.circle(W - 11, y, 9), 9)
    s.slab(body, 0, 15, 8.5, ENAMEL)
    s.slab(np.maximum(s.rect(-80, 5, W - 8, H + 80, 40) + 4.5, 0 * s.x - 99), 13, 19, 5, ENAMEL)
    s.turn = ramp(s.x, 236, 244)
    # The channel of the keys.
    s.slab(s.rect(3.5, 12, 223.5, 47.6, 8), 19, 14, 2.6, BLACK)
    # A teak frame with brass straps on its corners, as on a chart table.
    x0, y0, x1, y1 = 5, 50, 241, 284
    d = s.rect(x0, y0, x1, y1, 3)
    prof = 18 + 5 * np.sin(np.clip(-d / 4, 0, 1) * np.pi / 2)
    side = np.minimum(s.x - x0, x1 - s.x) < np.minimum(s.y - y0, y1 - s.y)
    s.teak(s.cover(d) * ~side, prof)
    s.teak(s.cover(d) * side, prof, True)
    for a, b, c, e in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        u, v = (s.x - a) * c, (s.y - b) * e
        arm = np.maximum(d + 0.2, np.maximum(u, v) - 27)
        s.lay(s.cover(arm), prof + 0.9 * np.clip(-arm / 0.8, 0, 1), BRASS)
    window(s, 17, 60, 229, 272, 21, 3, 1.6, GUN)
    for a, b, c, e in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        s.screw(a + c * 22, b + e * 4.8, 2.1, BRONZE, 0.0, 0.7)
        s.screw(a + c * 5.2, b + e * 22, 2.1, BRONZE, np.pi / 2, 0.7)
    for y in (92, 262):
        s.screw(W - 10.5, y, 4.4, BRASS, 0.1)
    for a, b in (((x1 - 5, y0 + 28), 24), ((x0 + 5, y0 + 28), 20), ((x1 + 4, y0 + 6), 46), ((x1 + 4.4, 196), 0)):
        if b:
            s.grease([a, (a[0] + 0.5, a[1] + b * 0.7)], 3.8, 0.78, 0.03)
    for x, k in ((x0 + 29, 1), (x1 - 29, -1)):
        s.grease([(x, y0 + 6.5), (x + 13 * k, y0 + 7)], 1.8, 0.8, 0.05)
        s.grease([(x, y1 - 3), (x + 16 * k, y1 - 2.6)], 2.0, 0.85, 0.05)
    s.grease([(x1 - 5, y1 - 30), (x1 - 4.6, y1 - 40)], 3.0, 0.65, 0.04)
    d = s.circle(233.5, 34, 7.6)
    s.slab(d - 1.6, 19, 20, 1, BLACK)
    a = np.arctan2(s.y - 34, s.x - 233.5)
    s.lay(s.cover(d), 20 + 5 * np.sin(np.clip(-d / 2.4, 0, 1) * np.pi / 2) - 0.7 * np.cos(a * 26) * ramp(-d, 2.6, 0.4), BRASS)
    s.lay(s.cover(np.maximum(np.abs((s.x - 233.5) + (s.y - 34) * 0.6) - 0.6, s.circle(231.4, 30.6, 3))), 24, HOLE)
    s.rub(238, 180, 7, 60, 0.45)
    s.rub(120, 279, 80, 8, 0.7)
    s.touch(246, 176, 7, 16)
    s.rub(224, 10, 20, 6, 0.46)
    s.rub(248, 128, 4, 26, 0.40)
    s.grease([(227, 43), (240, 44)], 1.5, 0.55)
    kit.save('map', s)


def the_lead():
    # A voice pipe, its whistle hanging on a chain.
    s = Cast(56, 200, 22)
    a = 0.0
    cx, cy = 31.0, 70.0
    u = (s.x - cx) * np.cos(a) - (s.y - cy) * np.sin(a)
    v = (s.x - cx) * np.sin(a) + (s.y - cy) * np.cos(a)
    u = np.where(v > 0, s.x - cx, u)
    r = 5.8 + 11.5 * np.clip((-v - 22) / 36, 0, 1) ** 2.1
    s.lay(s.cover(np.maximum(np.abs(u) - r, -56 - v)), 4 + np.sqrt(np.maximum(r * r - u * u, 0)), BRASS)
    for y0, y1 in ((-24, -17), (-6, 0)):
        w = np.maximum(np.abs(u) - 7.4, np.maximum(y0 - v, v - y1))
        s.lay(s.cover(w), 5 + np.sqrt(np.maximum(7.4 ** 2 - u * u, 0)) * np.clip(-w / 1.0, 0.75, 1), BRONZE)
    q = np.hypot(u / 17.6, (v + 56) / 6.4)
    s.lay(s.cover((q - 1) * 6.4), 17 + 0 * q, BRASS)
    s.lay(s.cover((q - 0.86) * 6.4), 16 - 9 * ramp(0.86 - q, 0, 0.5), BRONZE)
    s.col *= (1 - 0.85 * ramp(0.90 - q + 0.25 * (v + 56) / 6.4, 0.0, 0.35) * s.cover((q - 0.86) * 6.4))[..., None]
    s.metal *= 1 - 0.8 * ramp(0.86 - q, 0, 0.3)
    # The whistle that closes it, on its chain.
    for i in range(13):
        k = i / 12
        px, py = 41 + 3.6 * np.sin(k * 1.57), 15 + 30 * k
        s.slab(s.circle(px, py, 1.25 if i % 2 else 0.95), 12, 14, 1.2, BRASS)
    s.slab(s.rect(40.5, 45, 47.5, 54, 2), 10, 15, 2.5, BRASS)
    s.slab(s.rect(39, 48, 49, 50.6, 1), 14, 17, 1.2, BRONZE)
    kit.save('lead', s)


def deck(w, seed, wrap=False, left=False, right=False, rail=(-60, 9999)):
    s = Cast(w, DECK + LIP, seed, wrap)
    s.slab(s.rect(-60, LIP - 0.5, w + 60, DECK + LIP + 60), 0, 14, 7, ENAMEL)
    x0, x1 = (19 if left else -80), (w - 19 if right else w + 80)
    ends = [s.x] * (not left) + [w - s.x] * (not right)
    s.even = 0.35 if wrap else ramp(np.minimum.reduce(ends), 6, 50)
    s.turn = np.maximum(ramp(-s.x, -14, -6) if left else 0 * s.x, ramp(s.x, w - 14, w - 6) if right else 0 * s.x)
    # The tray: a brass bead, a dark wall, the lining.
    d = s.rect(x0 - 7.5, LIP + 19, x1 + 7.5, DECK + LIP - 1, 11)
    s.H += 1.1 * ramp(-d, -2.2, 0.6)
    s.line(d + 1.95, 0.5)
    s.slab(d + 3.4, 15.1, 4, 3.4, BLACK)
    s.slab(s.rect(x0, LIP + 25, x1, DECK + LIP - 8, 4), 4, 4, 1, GLASS)
    # The teak rail along its edge.
    d = s.rect(rail[0], LIP - 12, rail[1], LIP + 4.4, 4)
    t = np.clip(-d / 5, 0, 1)
    s.teak(s.cover(d), 13 + 6 * np.sin(t * np.pi / 2))
    return s


def foot(s, x0, x1, n):
    """Where boots knock against the tray."""
    y = DECK + LIP - 2.6
    for x in s.rng.uniform(x0, x1, max(2, n // 3)):
        s.rub(x, y, 13, 3.4, 0.34)
    s.scuff(x0, x1 - 16, y, n, 0.9)


def band(s, x, w=8):
    """A brass saddle over the rail."""
    d = s.rect(x - w / 2, LIP - 13, x + w / 2, LIP + 5.4, 1.5)
    t = np.clip(-s.rect(x - 90, LIP - 13, x + 90, LIP + 5.4, 4) / 5.5, 0, 1)
    s.lay(s.cover(d), 14 + 6 * np.sin(t * np.pi / 2) - 0.8 * np.clip(1 + d / 0.8, 0, 1), BRASS)
    s.screw(x, LIP - 3.8, 2.3, BRONZE, 0, 0.6)


def the_deck():
    s = deck(480, 11, wrap=True)
    for x in (120, 360):
        band(s, x)
    for x in (60, 180, 300, 420):
        s.screw(x, LIP + 11.4, 3.6, BRASS)
    s.rub(60, LIP - 4, 60, 7, 0.5)
    s.rub(300, LIP - 4, 50, 7, 0.42)
    foot(s, 0, 480, 14)
    kit.save('deck', s)
    s = deck(176, 13, left=True, rail=(62, 9999))
    # The voice pipe comes over the edge and goes down through a flange.
    d = s.rect(16, LIP + 4.6, 50, LIP + 17.2, 5.5)
    s.slab(d, 14, 17.5, 1.6, BRASS)
    for x in (20.6, 45.4):
        s.screw(x, LIP + 10.9, 2.0, BRONZE, 0.3, 0.6)
    u = s.x - 33
    s.lay(s.cover(np.maximum(np.abs(u) - 5.8, s.y - LIP - 11)), 15 + np.sqrt(np.maximum(5.8 ** 2 - u * u, 0)), BRASS)
    d = np.maximum(np.abs(u) - 8.2, np.abs(s.y - LIP - 9.6) - 3.6)
    nut = 17 + np.sqrt(np.maximum(8.6 ** 2 - u * u, 0)) * np.clip(-d / 1.1, 0.7, 1) - 1.1 * np.exp(-((np.abs(u) - 4.0) / 0.5) ** 2)
    s.lay(s.cover(d), nut, BRONZE)
    s.grease([(24, LIP + 16.6), (42, LIP + 16.8)], 2.0, 0.85)
    band(s, 66, 10)
    band(s, 171)
    s.tag(82, LIP + 6, 154, LIP + 17.4, ['ORDERS'], 9)
    s.touch(8, 74, 10, 26)
    foot(s, 18, 176, 5)
    s.rub(130, LIP - 4, 40, 7, 0.55)
    kit.save('deck_l', s)
    s = deck(176, 14, right=True, rail=(-60, 66))
    band(s, 5)
    band(s, 62, 10)
    s.slab(s.rect(79.5, LIP + 0.4, 120.5, LIP + 17.2, 7), 14, 10, 1.8, BLACK)
    s.tag(124.5, LIP + 4.6, 156, LIP + 15.6, ['STOW'], 8.2, screws=False)
    s.rub(100, LIP + 9, 27, 10, 0.52)
    s.grease([(84, LIP + 18.2), (117, LIP + 18.4)], 1.4, 0.6)
    s.rub(20, LIP - 4, 30, 7, 0.55)
    foot(s, 0, 150, 5)
    kit.save('deck_r', s)


def the_card():
    W, H = CARD_W, CARD_H
    s = Cast(W, H, 31)
    out = s.rect(11, 7, W + 80, H + 80, 30)
    s.slab(out, 0, 19, 7.5, ENAMEL)
    s.line(out + 8.0, 0.5)
    s.turn = np.maximum(ramp(-s.x, -34, -26), ramp(s.x, W - 14, W - 6))
    s.even = ramp(W - s.x, 2, 40)
    s.brush *= ramp(W - s.x, 0, 14)
    window(s, 35, 34, W - 16, H - 11, 19, 7, 5, EBON)
    s.tag(52, 16.4, 110, 28, ['UNIT'], 9.4)
    # The flap of a map case, hung over the edge.
    fx0, fx1 = 236, 436
    sag = 1.6 * np.sin((s.x - fx0) / (fx1 - fx0) * np.pi) + 1.2 * (s.fbm(30, 2) - 0.5)
    d = np.maximum(s.rect(fx0, 1.5, fx1, 40, 6), s.y - 28.6 - sag)
    fold = 1.1 * (s.fbm(22, 2) - 0.5) * 2
    s.canvas(s.cover(d), 19 + 4 * np.sin(np.clip(-d / 4, 0, 1) * np.pi / 2) + fold)
    s.stitch([(fx0 + 3, 4), (fx0 + 3, 25.8), (fx1 - 3, 25.8), (fx1 - 3, 4)])
    q = s.rect(fx0 + 60, 8.5, fx0 + 84, 21.5, 1.5)
    s.H += 0.8 * s.cover(q)
    s.col *= (1 + 0.16 * s.cover(q))[..., None]
    s.stitch([(fx0 + 62, 10.3), (fx0 + 82, 10.3), (fx0 + 82, 19.7), (fx0 + 62, 19.7), (fx0 + 62, 10.3)], 2.6, 1.6, 0.45)
    q = np.abs(s.circle(fx0 + 121, 17, 14.5)) + 2.2 * (s.fbm(12, 2) - 0.5)
    s.col *= (1 - 0.30 * ramp(-q, -1.7, -0.2) * s.cover(d) - 0.07 * s.cover(s.circle(fx0 + 121, 17, 14.5)) * s.cover(d))[..., None]
    for x in (fx0 + 44, fx1 - 44):
        q = s.rect(x - 6, -8, x + 6, 32, 4)
        s.leather(s.cover(q), 24.5 + 1.2 * np.clip(-q / 1.2, 0, 1), q)
        s.slab(s.circle(x, 25.5, 3.1), 25, 27.8, 2.4, BRASS)
    s.touch(176, 21, 30, 7)
    s.grease([(18, 155), (17.6, 170)], 2.2, 0.8, 0.03)
    # The grab strap.
    q = s.rect(14, 50, 27, 154, 5)
    bow = 5 * np.sin(np.clip((s.y - 50) / 104, 0, 1) * np.pi)
    s.leather(s.cover(q), 20 + bow + 1.6 * np.clip(-q / 1.6, 0, 1), q)
    s.stitch([(16.4, 66), (16.4, 138)])
    s.stitch([(24.6, 66), (24.6, 138)])
    for y in (57, 147):
        s.slab(s.rect(12, y - 6, 29, y + 6, 3), 20, 24, 2, BRASS)
        s.screw(20.5, y, 3.4, BRONZE)
    s.rub(20.5, 102, 8, 22, 0.42)
    s.rub(178, 10, 44, 4.2, 0.46)
    s.rub(26, 20, 11, 12, 0.42)
    kit.save('card', s)
    s = Cast(14, H, 32)
    out = s.rect(-80, 7, 12, H + 80, 11)
    s.slab(out, 0, 19, 7.5, ENAMEL)
    s.line(out + 8.0, 0.5)
    s.turn, s.even = 1 + 0 * s.x, 0.0
    s.brush *= ramp(s.x, 0, 10)
    kit.save('end', s)


def the_pod():
    W, H = POD_W, POD_H
    s = Cast(W, H, 41)
    dials = [(g[0] + 45, g[3] - 3) for g in (POWER, SUPPLY)]
    body = s.rect(4, 18, W - 4, H + 60, 22)
    for cx, cy in dials:
        body = smin(body, s.circle(cx, cy, 57), 12)
    s.slab(body, 4, 24, 7, ENAMEL)
    for g, (cx, cy) in zip((POWER, SUPPLY), dials):
        window(s, cx + 20, g[1] + 8, g[2] + 1, g[3], 24, 5, 3.6, EBON)
        d = -smin(-s.circle(cx, cy, 43.4), g[3] + 0.2 - s.y, 5)
        # The ring is cast thinner beside the figures.
        out = -smin(-s.circle(cx - 1.6, cy, 47.4), g[3] + 5.4 - s.y, 8)
        s.groove(out - 0.6, 0.8, 1.0)
        t = np.clip(-out / np.maximum(d - out, 0.5), 0, 1)
        s.lay(s.cover(out), 24.6 + 2.6 * ramp(t, 0, 0.32) - 1.2 * ramp(t, 0.45, 0.85), BRASS)
        s.slab(d, 26, 19, 2.6, BLACK)
        s.slab(d + 1.6, 19, 19, 1, FACE)
        q = np.hypot(s.x - cx, s.y - cy) / 43
        on = s.cover(d + 1.6)
        s.col *= (1 + on * (0.55 - 0.9 * q))[..., None]
        # The glass over it catches the lamp.
        c = on * ramp(-s.circle(cx, cy, 39), -1, 1) * ramp(s.circle(cx + 9, cy + 13, 44), -1, 6) * ramp(cy - s.y, 0, 26)
        s.paint(c, 0x8f958c, 0.16)
    window(s, *MONEY, 24, 6, 4.4, EBON)
    s.grease([(14, 60), (30, 71.4), (90, 71.8)], 1.8, 0.7)
    s.rub(26, 24, 20, 9, 0.44)
    s.rub(300, 20, 52, 3.4, 0.42)
    s.rub(500, 7, 26, 4, 0.36)
    s.rub(618, 25, 14, 9, 0.46)
    s.grease([(609, 71), (560, 71.6)], 1.6, 0.7, 0.01)
    for x in (208, 432):
        s.screw(x, 45, 3.8, BRASS)
    kit.save('pod', s)


def pipe(s, y0=-20, y1=90):
    d = np.maximum(np.abs(s.x - 105) - 4.4, np.maximum(y0 - s.y, s.y - y1))
    s.lay(s.cover(d), 3 + np.sqrt(np.maximum(4.4 ** 2 - (s.x - 105) ** 2, 0)) * 1.3, BRONZE)


def the_rack():
    for name in ('mount', 'mount_sw', 'rail'):
        s = Cast(112, 62, 51 + len(name))
        pipe(s)
        if name == 'rail':
            s.slab(s.rect(98, 24, 116, 38, 3), 4, 11, 3, BRASS)
            kit.save(name, s)
            continue
        m = RED if name == 'mount_sw' else ENAMEL
        s.slab(s.rect(92, 20, 118, 42, 4), 3, 12, 4, m)
        s.screw(106, 31, 3.2, BRASS, np.pi / 2)
        f = s.rect(2.5, 1.2, 102, 60.8, 10)
        s.slab(f, 5, 17, 5, m)
        d = s.rect(10, 8, 96, 54, 3)
        s.slab(d - 1.6, 17, 11, 1.8, BLACK)
        s.slab(d, 11, 11, 1, GLASS)
        kit.save(name, s, wear=0.7)
    s = Cast(112, 12, 52)
    pipe(s, 6)
    s.slab(s.rect(98.5, 2, 111.5, 30, 4), 4, 12, 4, BRASS)
    kit.save('rack', s)


def press(name, s, up, on, deep, dirt):
    """Standing: its upper edge catches the lamp. Pushed in: the rim shades it."""
    rgb, a = s.render(dirt=dirt, light=1.12 if on else 0.8)
    face = s.cover(up)
    if on:
        k = face * np.exp(-((up + 1.9) / 1.0) ** 2) * ramp(np.gradient(up, 1 / S)[0], 0.2, -0.8)
        rgb = rgb + (hexc(0xc9b08c) * 0.26) * k[..., None]
    else:
        top = np.clip(s.y - 2, 0, None)
        rgb = rgb * (1 - face * 0.75 * np.exp(-(top / deep) ** 1.5))[..., None]
    kit.keep(name, np.clip(rgb, 0, 1), a)


def the_small():
    w, h = 164, 134
    for name, z0, z1, m in (('rim', 0, 5.0, GUN), ('rim_on', 0, 5.5, BRIGHT), ('rim_in', 3, -1.5, GUN)):
        s = Cast(w, h, 61)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 7), z0, z1, 3.0 if z1 < 0 else 2.3, m)
        s.slab(s.rect(3.8, 3.8, w - 3.8, h - 3.8, 4), z1, z1 - 3.5, 1.4, BLACK)
        rgb, a = s.render(dirt=0.7, light=1.12 if z1 > 0 else 0.85)
        hole = 1 - np.clip(s.rect(4.4, 4.4, w - 4.4, h - 4.4, 3.6) * S + 0.5, 0, 1)
        d = np.minimum(np.minimum(s.x - 4.4, w - 4.4 - s.x) * 1.4, np.minimum((s.y - 4.4) * (0.8 if z1 > 0 else 0.4), (h - 4.4 - s.y) * 2))
        dim = 0.62 * np.exp(-np.clip(d, 0, None) / 1.8)
        kit.keep(name, rgb * (1 - hole[..., None]), a * (1 - hole) + dim * hole)
    w, h = 116, 72
    for name, z in (('btn', 9.0), ('btn_in', -4.0)):
        s = Cast(w, h, 81)
        up, on = s.rect(2.0, 2.0, w - 2, h - 2, 7.6), z > 0
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 9), 0, 2.0, 1.2, BRONZE if on else DIM)
        s.slab(up, 0.5, z, 5.0, CAP if on else SUNK)
        if on:
            s.H -= nd.gaussian_filter(1.5 * ramp(-up, 4, 12), 1.5 * S)
            s.rub(w / 2, h / 2, w * .3, h * .3, 0.10)
        press(name, s, up, on, 11, 0.8)
    for i, name in enumerate(('blank', 'blank_b')):
        s = Cast(w, h, 87 + i)
        d = s.rect(0.6, 0.6, w - .6, h - .6, 7)
        s.slab(d, 0, 3.0, 2.4, SHADE)
        s.slab(d + 7, 3.0, 6.0, 3.0, SHADE)
        s.brush *= 0.6
        for k, (x, y) in enumerate(((7.6, 7.6), (w - 7.6, h - 7.6), (7.6, h - 7.6), (w - 7.6, 7.6))):
            s.screw(x, y, 2.3, GUN if i and k == 1 else BRONZE, (0.0, 0.5, 2.4, 1.2)[k] if i else (1.9, 0.2, 0.9, 0.0)[k], 0.9)
        if i:
            s.rub(w - 20, 13, 20, 9, 0.42)
            s.grease([(8, h - 5), (24, h - 4.6)], 1.8, 0.7)
        else:
            s.rub(24, h - 13, 24, 8, 0.36)
            s.touch(76, 30, 24, 12, 1.09)
        kit.save(name, s, light=0.8, wear=0.8)
    w, h = 170, 34
    for name, z in (('key', 7.0), ('key_in', -3.0)):
        s = Cast(w, h, 82)
        up, on = s.rect(1.8, 1.8, w - 1.8, h - 1.8, 4.8), z > 0
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 6), 0, 1.8, 1.0, BRONZE if on else DIM)
        s.slab(up, 0.5, z, 3.4, CAP if on else SUNK)
        press(name, s, up, on, 8, 0.7)
    w, h = 760, 40
    s = Cast(w, h, 71)
    d = s.rect(1, -40, w - 1, h - 1, 15)
    s.slab(d, 0, 11, 5, ENAMEL)
    d = s.rect(9, -40, w - 9, h - 8.5, 8)
    s.line(d - 1.9, 0.5)
    s.slab(d, 11, 5, 2, BLACK)
    s.slab(d + 1.5, 5, 5, 1, GLASS)
    kit.save('plate', s)


for names, make in ((('map',), the_map), (('lead',), the_lead), (('deck', 'deck_l', 'deck_r'), the_deck), (('card', 'end'), the_card),
                    (('pod',), the_pod), (('mount', 'mount_sw', 'rail', 'rack'), the_rack), (('small',), the_small)):
    if want(*names):
        make()
if not ONLY:
    kit.pack()
