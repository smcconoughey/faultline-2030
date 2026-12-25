# The North Korean console, an old signal box: python3 korea.py <output folder>
# Needs numpy, scipy and pillow, and two faces, both SIL OFL 1.1: FL_SIGN (Do Hyeon)
# and FL_HAND (Nanum Pen Script) name the files.
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
from steel import *
from kit import DECK, Kit

face = lambda k, f: os.environ.get(k, f'{HERE}/fonts/{f}')
SIGN = face('FL_SIGN', 'DoHyeon-Regular.ttf')
HAND = face('FL_HAND', 'NanumPenScript-Regular.ttf')

MW, MH, CW, CH, PW, PH, LIP = 268, 296, 466, 184, 640, 88, 16
MEASURES = dict(
    map_size=(MW, MH), map_glass=(17, 74, 229, 286), map_keys=(8, 31, 219, 59),
    card_size=(CW, CH), card_glass=(38, 44, 452, 174),
    lip=(LIP,), well=(17, 25, 17, 152),
    pod_size=(PW, PH), pod_sink=(23,),
    pod_power=(33, 46, 194, 72), pod_money=(223, 39, 417, 71), pod_supply=(446, 46, 607, 72),
    meter='bulbs', scan=(0,),
    text=0xf4ead2, dim=0xc9b896, line=0x6b4a30, gold=0xffcf5a, good=0xb7d45e, warn=0xf3a640, bad=0xf2563f,
    glass=0x100b08, name=0xa3c3d6,
)

LACQ = Mat(0x6a2d1f, 0.0, 0.62, 0.7, dirt=0.75)
LACQ2 = Mat(0x5a271c, 0.0, 0.62, 0.7, dirt=0.75)
BAKE = Mat(0x38200f, 0.0, 0.66, 0.0, dirt=0.7)
COAL = Mat(0x211812, 0.0, 0.62, 0.0, dirt=0.7)
WOOD = Mat(0x7d4c26, 0.0, 0.42, 0.0, dirt=0.9)
BRAS = Mat(0xa8823a, 0.75, 0.55, 0.0)
OLDB = Mat(0x7e6230, 0.7, 0.45, 0.0)
IRON = Mat(0x24211e, 0.3, 0.4, 0.0)
CREAM = Mat(0xb3a683, 0.0, 0.72, 0.0, dirt=0.75)
CHINA = Mat(0xd6d1c0, 0.0, 0.85, 0.0, dirt=0.8)
CLOTH = Mat(0x6d4b2d, 0.0, 0.12, 0.0)
COTTON = Mat(0xb3a37e, 0.0, 0.08, 0.0, dirt=1.2)
BUTTON = Mat(0x4e2c17, 0.0, 0.66, 0.0, dirt=0.6)
PAPER = Mat(0xa89a74, 0.0, 0.1, 0.0, dirt=0.6)
GLAZE = Mat(0x100b08, 0.0, 0.3, 0.0, dirt=0.2)
RED = 0x8e2118


class Board(Sheet):
    """A sheet with the stuffs of a signal box."""

    # ---- stuffs ----
    def tint(self, cov, col):
        self.col += (hexc(col) - self.col) * cov[..., None]

    def streak(self, across, down, seed=0):
        md = [('wrap' if self.wrap else 'nearest') if i else 'nearest' for i in (0, 1)]
        n = nd.gaussian_filter(self.rng.standard_normal(self.shape).astype(np.float32), (down * S, across * S), mode=md)
        return n / (n.std() + 1e-6)

    def marble(self, cov, light=0x6a3a18, dark=0x150c07, a=0.6, low=0.6):
        """The swirl of cheap Bakelite."""
        big, mid = self.fbm(38, 3), self.fbm(13, 4)
        u = self.x * 5 / 480 + self.y * 0.03 + 4.2 * big + 0.9 * mid
        vein = np.exp(-(np.sin(np.pi * u) / 0.30) ** 2) * ramp(self.fbm(18, 3), 0.36, 0.62)
        self.tint(cov * a * vein, light)
        self.tint(cov * a * low * np.exp(-(np.sin(np.pi * (u + 0.42)) / 0.3) ** 2), dark)

    def grain(self, cov, upright=False, light=0x9d6a37, dark=0x41230f):
        g = (lambda a, b: self.streak(b, a)) if upright else self.streak
        fine, broad = g(20, 0.35), g(46, 1.6)
        self.tint(cov * np.clip(0.30 * broad + 0.22 * fine, 0, 0.75), light)
        self.tint(cov * np.clip(-0.34 * broad - 0.26 * fine, 0, 0.8), dark)
        self.H -= cov * np.clip(-fine - 1.1, 0, 1) * 0.35

    def brushed(self, cov):
        """Lacquer laid on by hand, coat over coat."""
        n, m = self.streak(24, 0.9), self.fbm(34, 2)
        self.col *= 1 + (cov * (0.012 * n + 0.22 * (m - 0.5)))[..., None]
        self.H += cov * (0.006 * n + 0.9 * (m - 0.5))

    def flake(self, cx, cy, r, col=0x8d8a66, tall=1.0, deep=0.35):
        """The last coat gone, an older one under it."""
        n = self.fbm(3.2, 3)
        d = np.hypot(self.x - cx, (self.y - cy) / tall) - r + (n - 0.5) * r * 2.6
        c = self.cover(d) * self.A
        self.tint(c * 0.85, col)
        self.H -= deep * c

    def bare_wood(self, cov, a=0.5):
        n = self.fbm(4, 4)
        k = ramp(n + a - 0.5, 0.5, 0.62) * cov
        self.tint(k * 0.7, 0xa07f52)
        self.gloss *= 1 - 0.6 * k

    def dry(self):
        """Lettering that is part of the thing, not paint that wears off it."""
        self.col += (self.ink[..., :3] - self.col) * self.ink[..., 3:]
        self.ink[:] = 0

    # ---- shapes ----
    def turned(self, cx, pts, z, m, k=1.0, lie=False):
        """Something off a lathe seen from the side: (y, half width) from top to foot."""
        u, v = (self.y, self.x) if lie else (self.x, self.y)
        ys, hs = zip(*pts)
        hw = np.interp(v, ys, hs)
        sl = (np.interp(v + 0.25, ys, hs) - np.interp(v - 0.25, ys, hs)) / 0.5
        d = np.maximum((np.abs(u - cx) - hw) / np.sqrt(1 + sl * sl), np.maximum(ys[0] - v, v - ys[-1]))
        c = self.cover(d)
        self.lay(c, z + k * np.sqrt(np.maximum(hw * hw - (u - cx) ** 2, 0)), m)
        return c

    def fluted(self, x0, y0, x1, y1, z, n, depth, m, up=0.6, lie=False, stop=4):
        """A half column with flutes; they end short of its ends."""
        u, v, a0, a1, b0, b1 = (self.y, self.x, y0, y1, x0, x1) if lie else (self.x, self.y, x0, x1, y0, y1)
        r = (a1 - a0) / 2
        q = np.clip((u - (a0 + a1) / 2) / r, -1, 1)
        th = np.arcsin(q)
        ends = ramp(np.minimum(v - b0, b1 - v), stop * 0.5, stop * 0.5 + 2.5) if stop else 1
        dip = ends * np.abs(np.cos(n * th))
        c = self.cover(self.rect(x0, y0, x1, y1, 0.6))
        self.lay(c, z + up * r * np.sqrt(1 - q * q) - depth * dip * np.sqrt(np.clip(1 - 0.75 * q * q, 0, 1)), m)
        self.extra = np.maximum(self.extra, c * 0.75 * dip ** 3)
        self.tint(c * 0.55 * np.clip(1 - dip * 2.4, 0, 1) * ends, 0x8a5a34)
        return c

    def line(self, pts):
        """Signed distance to a line of points, and how far along."""
        d, t, run = np.full(self.shape, 1e9, np.float32), np.zeros(self.shape, np.float32), 0.0
        for (ax, ay), (bx, by) in zip(pts[:-1], pts[1:]):
            ex, ey = bx - ax, by - ay
            ln = float(np.hypot(ex, ey)) + 1e-9
            k = np.clip(((self.x - ax) * ex + (self.y - ay) * ey) / (ln * ln), 0, 1)
            q = np.hypot(self.x - ax - ex * k, self.y - ay - ey * k)
            side = np.where((self.x - ax) * ey - (self.y - ay) * ex > 0, 1.0, -1.0)
            near = q < np.abs(d)
            d, t = np.where(near, q * side, d), np.where(near, run + k * ln, t)
            run += ln
        return d, t

    def cord(self, pts, r, z, tapes=(), light=0xb59c6c, m=CLOTH):
        """Cloth covered cable, patched with cotton tape from t0 to t1."""
        d, t = self.line(pts)
        th = np.arcsin(np.clip(d / r, -1, 1))
        wave = np.sin(t * np.pi / 2.6 + 2.6 * th) * np.sin(t * np.pi / 2.6 - 2.6 * th)
        c = self.cover(np.abs(d) - r)
        self.lay(c, z + np.sqrt(np.maximum(r * r - d * d, 0)) + 0.16 * wave, m)
        self.tint(c * ramp(wave, 0.05, 0.6) * 0.7, light)
        for t0, t1 in tapes:
            q = r + 1.1 + 0.25 * np.sin((t + 0.5 * d) * 2 * np.pi / 3.4)
            c = self.cover(np.maximum(np.abs(d) - q, np.abs(t - (t0 + t1) / 2 + 0.25 * d) - (t1 - t0) / 2))
            self.lay(c, z + np.sqrt(np.maximum(q * q - d * d, 0)) + 0.4 * np.abs(np.sin((t + 0.5 * d) * np.pi / 3.4)), COTTON)
            self.tint(c * ramp(self.fbm(5, 3), 0.45, 0.7) * 0.6, 0x5c4a30)

    def twine(self, pts, r, z, every=13.0, m=CLOTH, light=0xb59c6c):
        """Two cloth wires wound round each other."""
        d = self.line(pts)[0]
        t = self.y if pts[0][0] == pts[-1][0] else self.x
        base = np.where(self.A > 0.02, self.H, -99)
        for k in (0, 1):
            ph = t * 2 * np.pi / every + k * np.pi
            q = d - r * 0.95 * np.sin(ph)
            h = z + 0.8 * r * np.cos(ph) + np.sqrt(np.maximum(r * r - q * q, 0))
            c = self.cover(np.abs(q) - r) * (1 if k == 0 else ((h > self.H) | (self.A < 0.5) | (self.H <= base)))
            self.lay(c, h, m)
            wave = np.sin(t * 2 * np.pi / 2.6 + (1.5 if k else -1.5) * q)
            self.tint(c * ramp(wave, 0.1, 0.8) * (0.55 if k else 0.3), light)

    # ---- fixtures ----
    def screw(self, x, y, r=2.4, m=BRAS):
        self.bolt(x, y, r, 1.5, m, kind='slot')

    def enamel(self, x0, y0, x1, y1, z, word, size, chips=(), upright=False, screws=True, ink=0x231310, gap=0.12):
        """A sign of cream enamel with a red border, its corners knocked off."""
        d = self.rect(x0, y0, x1, y1, 2.0)
        self.slab(d, z, z + 1.8, 1.0, IRON)
        self.lay(self.cover(d + 0.5), z + 1.8 + 1.3 * np.sin(np.clip(-d / 4.5, 0, 1) * np.pi / 2), CREAM)
        inner = self.cover(d + 0.5)
        self.tint(inner * ramp(self.fbm(9, 3), 0.55, 0.8) * 0.35, 0xa98e5a)
        self.tint(self.cover(np.abs(d + 2.7) - 0.75), RED)
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        if upright:
            n = len(word)
            for i, c in enumerate(word):
                self.text(SIGN, c, cx, cy + (i - (n - 1) / 2) * size * 1.06, size, ink, 1, 'mm')
        else:
            self.text(SIGN, word, cx, cy + 0.2, size, ink, 1, 'mm', gap)
        self.dry()
        # Hair cracks where the sheet was bent, then the corners.
        k = self.fbm(9, 3)
        self.tint(inner * np.exp(-((k - 0.47) / 0.012) ** 2) * ramp(self.fbm(16, 2), 0.5, 0.62) * 0.55, 0x4a3420)
        fine = self.fbm(2.4, 3)
        for x, y, r in chips:
            q = np.hypot(self.x - x, self.y - y) - r * 1.25 + (fine - 0.5) * 2.4 * r
            c = self.cover(q) * inner
            self.tint(self.cover(q - 0.8) * inner * 0.75, 0x7a431f)
            self.tint(c, 0x1b1a1b)
            self.ink *= 1 - c[..., None]
            self.H -= 0.8 * c
            self.gloss *= 1 - 0.5 * c
        if screws:
            for x, y in (((cx, y0 + 5), (cx, y1 - 5)) if upright else ((x0 + 5.6, cy), (x1 - 5.6, cy))):
                self.tint(np.clip(self.cover(np.abs(self.x - x) - 0.9 - 0.4 * (fine - 0.5)), 0, 1) * inner * (self.y > y) * np.clip(1 - (self.y - y) / 9, 0, 1) * 0.6, 0x7d4a22)
                self.bolt(x, y, 1.7, 1.2, OLDB, kind='slot')

    def knob(self, x, y, r, z):
        """A porcelain knob from the front, a screw through it."""
        d = self.circle(x, y, r)
        self.lay(self.cover(d), z + 3.2 * np.sin(np.clip(-d / (r * 0.55), 0, 1) * np.pi / 2) - 0.9 * np.exp(-((d + r * 0.62) / 0.7) ** 2), CHINA)
        self.bolt(x, y, r * 0.34, 0.8, OLDB, kind='slot')

    def insulator(self, cx, top, h, w, z):
        """Porcelain on an iron pin, seen from the side."""
        q = lambda *p: [(top + t * h, k * w) for t, k in p]
        self.turned(cx, q((0.7, 0.12), (1.1, 0.12)), z, IRON)
        self.turned(cx, q((0, 0.12), (0.04, 0.24), (0.11, 0.30), (0.17, 0.30), (0.22, 0.19), (0.34, 0.19), (0.39, 0.32), (0.47, 0.44), (0.57, 0.47),
                          (0.60, 0.44), (0.62, 0.34), (0.68, 0.36), (0.78, 0.48), (0.88, 0.50), (0.91, 0.44), (0.93, 0.3)), z + 1, CHINA)

    def slip(self, x0, y0, x1, y1, z, rows, size, clip=True):
        """A paper label written by hand, held by a brass clip."""
        n = self.fbm(7, 4)
        d = self.rect(x0, y0, x1, y1, 0.4) + 0.5 * (n - 0.5)
        c = self.cover(d)
        lift = 1.6 * ramp(self.x, x1 - 10, x1) * ramp(self.y, y1 - 9, y1)
        self.lay(c, z + 0.7 + lift, PAPER)
        self.tint(c * ramp(n, 0.5, 0.75) * 0.45, 0x9a7a45)
        self.tint(c * np.exp(d / 1.6) * 0.35, 0x7c5b30)
        self.tint(self.cover(np.abs(d + 2.2) - 0.3) * 0.6, RED)
        for i, t in enumerate(rows):
            y = y0 + (y1 - y0) * (i + 0.9) / (len(rows) + 0.75) + (1 if clip else 0)
            self.text(HAND, t, x0 + 5, y, size, 0x1f2236, 0.9, 'lm', 0.01)
        self.dry()
        if clip:
            cx = (x0 + x1) / 2
            self.slab(self.rect(cx - 17, y0 - 5, cx + 17, y0 + 3.2, 1.6), z + 1, z + 4, 1.8, BRAS)
            self.groove(np.maximum(np.abs(self.y - y0 - 0.6), np.abs(self.x - cx) - 15), 0.5, 0.9)
            self.bolt(cx, y0 - 2.2, 1.5, 1.0, OLDB, kind='slot')

    def glazing(self, x0, y0, x1, y1, z, rim=8, m=COAL, brass=True, deep=8):
        """A dark glass in a Bakelite frame, stepped, with a brass fillet."""
        d = self.rect(x0 - rim, y0 - rim, x1 + rim, y1 + rim, 3.0)
        self.slab(d, z, z + 3.2, 2.2, m)
        self.marble(self.cover(d), a=0.7)
        q = self.rect(x0 - rim * .5, y0 - rim * .5, x1 + rim * .5, y1 + rim * .5, 2.0)
        self.slab(q, z + 3.2, z + 1.4, 1.0, m)
        if brass:
            self.slab(self.rect(x0 - 2, y0 - 2, x1 + 2, y1 + 2, 1.5), z + 1.4, z + 3.0, 0.7, BRAS)
            self.slab(self.rect(x0 - 0.9, y0 - 0.9, x1 + 0.9, y1 + 0.9, 1.0), z + 3.0, z - deep, 2.6, COAL)
        else:
            self.slab(self.rect(x0 - 2, y0 - 2, x1 + 2, y1 + 2, 1.5), z + 1.4, z - deep, 2.6, COAL)
        self.slab(self.rect(x0, y0, x1, y1, 0.6), z - deep, z - deep, 1, GLAZE)

    def mend(self, x, y, sx, sy, z):
        """A cracked corner held by a brass angle."""
        b = lambda x0, y0, x1, y1: self.rect(min(x + sx * x0, x + sx * x1), min(y + sy * y0, y + sy * y1), max(x + sx * x0, x + sx * x1), max(y + sy * y0, y + sy * y1), 0.5)
        crack = self.path([(x + sx * 30, y), (x + sx * 27, y + sy * 3), (x + sx * 29, y + sy * 5), (x + sx * 26, y + sy * 8)])[0]
        self.H -= 1.2 * self.cover(crack - 0.5)
        self.tint(self.cover(crack - 0.5) * 0.8, 0x0a0605)
        self.slab(np.minimum(b(0.6, 0.6, 23, 6.4), b(0.6, 0.6, 6.4, 23)), z, z + 1.8, 0.8, BRAS)
        for u, v in ((3.5, 3.5), (19, 3.5), (3.5, 19)):
            self.bolt(x + sx * u, y + sy * v, 1.5, 0.9, OLDB, kind='slot')

    def body(self, pts, z, m=LACQ, bevel=5.0, trim=4.4, r=0.8, nicks=()):
        """A box of lacquered sheet, a brass line following its steps."""
        d = self.poly(pts, r)
        for n in nicks:
            d = self.nick(d, *n)
        c = self.cover(d)
        self.slab(d, 0, z, bevel, m)
        self.brushed(c)
        if trim:
            t = self.cover(np.abs(d + trim + 1.5) - 0.8)
            self.lay(t, self.H + 1.0, BRAS)
        return d

    # ---- light ----
    def render(self, wear=1.0, coats=1.0, **k):
        # Lacquer goes coat by coat: the old grey-green first, bare steel after it.
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        H = np.where(self.A > 0.02, self.H, 0)
        rise = lambda s, q: np.clip((H - nd.gaussian_filter(H, s * S, mode=md)) / q, 0, 1)
        blot, fine = self.fbm(26, 3), self.fbm(4, 4)
        q = (rise(1.3, 0.9) + 0.7 * rise(3.2, 2.4)) * (0.05 + 1.15 * fine * ramp(blot, 0.40, 0.72)) + self.worn * (0.3 + 1.6 * fine)
        paint = (self.chips > 0.3) * self.chips * self.A
        old, rim = ramp(q * coats, 0.44, 0.50), ramp(q * coats, 0.32, 0.42)
        self.tint(paint * rim * (1 - old) * 0.8, 0x26100a)
        self.tint(paint * old, 0x8b8562)
        self.H -= 0.3 * paint * old
        self.chips *= 1 - 0.85 * ramp(self.fbm(12, 3), 0.62, 0.46)
        # Brass goes brown, and green where nobody rubs it.
        brass = self.cover(0.6 - self.metal * 1.0) * (self.chips < 0.01) * (self.col[..., 0] > self.col[..., 2] * 1.6)
        self.tint(brass * ramp(blot * 0.6 + fine * 0.4, 0.46, 0.62) * 0.5, 0x5a4524)
        self.tint(brass * ramp(fine, 0.62, 0.78) * 0.4, 0x54705a)
        rgb, a = super().render(wear=wear * 0.42, **k)
        return np.clip(rgb, 0, 1), a


# ---- cables that leave the map and go down behind the deck; both parts draw them ----
TIES = (112, 160, 208)


def cables(s, ox, oy):
    p = lambda q: [(x - ox, y - oy) for x, y in q]
    bow = lambda *q: s.bezier(*p(q), n=26)
    foot = MH + 10  # below the tray when it is down, too
    run = [(-20, 10)]
    for a, b in zip((TIES[0] - 60, *TIES[:-1]), TIES):
        run += [(a + (b - a) * t, 7.0 + 21 * t * (1 - t)) for t in np.linspace(0, 1, 13)[1:]]
    s.cord(bow((TIES[1], 9), (192, 22), (242, 10), (254, 54)) + bow((254, 54), (262, 88), (300, 66), (306, 130))[1:] + p([(307, foot)]), 2.5, 25, [(166, 184)], light=0xa8794c, m=Mat(0x3c2a20, 0, 0.12, 0))
    s.cord(p(run) + bow((TIES[2], 7.0), (242, 5), (262, 26), (264, 70))[1:] + bow((264, 70), (266, 102), (284, 80), (287, 130))[1:] + p([(288, foot)]), 3.0, 27, [(272, 296)])


def cornice(s, x0, x1, y0, y1, z, upright=False):
    """A strip of varnished wood along an edge."""
    d = s.rect(x0, y0, x1, y1, 1.6)
    c = s.cover(d)
    k = (s.x - x0) / (x1 - x0) if upright else (s.y - y0) / (y1 - y0)
    s.lay(c, z + 3.2 * np.sin(np.clip(-d / 3.2, 0, 1) * np.pi / 2) - 1.5 * np.exp(-((k - 0.62) / 0.10) ** 2), WOOD)
    s.grain(c, upright)
    s.bare_wood(c * np.exp(-((k - 0.2) / 0.22) ** 2), 0.42)
    return c


def column(s, x0, x1, y0, y1, z):
    """A Bakelite half column between two brass rings."""
    c = s.fluted(x0, y0 + 6, x1, y1 - 4, z, 4, 3.0, BAKE)
    s.marble(c, a=0.35)
    m = (x0 + x1) / 2
    for y, b in ((y0, BRAS), (y1 - 9, OLDB)):
        s.slab(s.rect(x0 - 2, y, x1 + 2, y + 9, 1), z + 2, z + 11, 2.0, b)
        s.groove(np.maximum(np.abs(s.y - y - 4.5), np.abs(s.x - m) - (x1 - x0) / 2 - 1), 0.7, 1.4)


def the_map(kit):
    s = Board(MW, MH, 21)
    W, H = MW, MH
    s.body([(-40, 14), (227, 14), (227, 25), (241, 25), (241, 37), (254, 37), (254, 49), (W - 2, 49), (W - 2, H + 40), (-40, H + 40)], 17, nicks=[(241, 26, 5, 1.6)])
    s.slab(s.rect(3, 27, 224, 63, 3), 17, 14.5, 1.6, COAL)
    s.glazing(17, 74, 229, 286, 17, rim=7)
    s.mend(10, 67, 1, 1, 20.5)
    column(s, 239, W - 5, 56, H - 3, 15)
    s.enamel(239, 138, W - 5, 190, 27, '지도', 15, [(239, 138, 4.2), (W - 5, 190, 3.0)], upright=True)
    # A split in the column, bound with tape.
    d = s.rect(238, 234, W - 4, 246, 1)
    c = s.cover(d)
    s.lay(c, 25 + 2.5 * np.sqrt(np.clip(1 - ((s.x - 251.5) / 14) ** 2, 0, 1)) + 0.8 * np.abs(np.sin((s.y + 0.18 * s.x) * np.pi / 3.6)), COTTON)
    s.tint(c * ramp(s.fbm(5, 3), 0.45, 0.7) * 0.6, 0x5c4a30)
    cornice(s, -6, 231, 8, 19, 16)
    for x in TIES:
        s.insulator(x, 0.5, 24, 19, 19)
    cables(s, 0, 0)
    s.flake(216, 23.5, 2.0)
    s.flake(247, 43, 2.2)
    s.flake(3, 180, 4.0, tall=2.2)
    s.flake(234.5, 185, 1.6, tall=2.0)
    s.rub(236, 30, 11, 9, 0.35)
    kit.save('map', s, dirt=0.9)


def lead(kit):
    s = Board(56, 200, 22)
    cables(s, MW - 6, MH - DECK - 68)
    kit.save('lead', s)


def deck(w, seed, wrap=False, left=False, right=False):
    """The run of console between the map and the card, with its tray."""
    s = Board(w, DECK + LIP, seed, wrap)
    L = LIP
    d = s.rect(-60, L - 2, w + 60, DECK + L + 60)
    s.slab(d, 0, 13, 4.0, LACQ)
    s.brushed(s.cover(d))
    x0, x1 = (17 if left else -60), (w - 17 if right else w + 60)
    q = s.rect(x0 - 8, L + 17.5, x1 + 8, DECK + L - 1.0, 3)
    s.slab(q, 13, 17, 2.4, COAL)
    s.marble(s.cover(q), a=0.75)
    s.slab(s.rect(x0 - 2.4, L + 22.6, x1 + 2.4, DECK + L - 5.6, 1.6), 17, 18.4, 0.7, BRAS)
    s.slab(s.rect(x0 - 1.2, L + 23.8, x1 + 1.2, DECK + L - 6.8, 1.0), 18.4, 5, 2.4, COAL)
    s.slab(s.rect(x0, L + 25, x1, DECK + L - 8, 0.6), 5, 5, 1, GLAZE)
    return s


def rail(s, w, x0=-60, x1=None):
    """Wood along the top of the deck, and the wires on their knobs."""
    cornice(s, x0, (w + 60) if x1 is None else x1, 7, 17.5, 12)


def wires(s, w, knobs, x0=-60, x1=None, bare=None):
    pts, ks = [(x0, 7.0)], sorted(knobs)
    for a, b in zip([ks[0] - 60] + ks, ks + [ks[-1] + 60]):
        pts += [(a + (b - a) * t, 6.0 + 6.5 * t * (1 - t) * 1.6) for t in np.linspace(0, 1, 9)[:-1]]
    pts = [p for p in pts if p[0] > x0] + [((w + 60) if x1 is None else x1, 7.0)]
    s.twine(pts, 1.9, 17, 12.0)
    for x in knobs if bare is None else bare:
        s.knob(x, 7.4, 6.2, 17)


def vent(s, x0, x1, first, every=60, n=8):
    """A strip of Bakelite under the wires, slotted to let the warm air out."""
    y = LIP + 9.6
    d = s.rect(x0, y - 6.2, x1, y + 6.2, 2)
    s.slab(d, 13, 11.4, 1.4, COAL)
    s.marble(s.cover(d + 1), a=0.45, low=0.3)
    x = first
    while x < x1 - 2:
        for i in range(n):
            at = x + (i - (n - 1) / 2) * 4.4
            s.slab(s.rect(at - 1.0, y - 3.7, at + 1.0, y + 3.7, 1.0), 11.4, 5, 0.9, HOLE)
        if x + every / 2 < x1 - 3:
            s.screw(x + every / 2, y, 1.7, OLDB)
        x += every


def decks(kit):
    s = deck(480, 11, wrap=True)
    rail(s, 480)
    vent(s, -60, 540, -30)
    wires(s, 480, [30, 90, 150, 210, 270, 330, 390, 450])
    kit.save('deck', s)

    s = deck(176, 13, left=True)
    rail(s, 176)
    vent(s, 97, 190, 146)
    s.screw(116, LIP + 9.6, 1.7, OLDB)
    wires(s, 176, [146, 86], bare=[146])
    s.enamel(24, 4.5, 90, 29.5, 17, '명령', 16, [(24, 4.5, 4.2), (90, 29.5, 5.0)])
    kit.save('deck_l', s)

    s = deck(176, 14, right=True)
    rail(s, 176)
    vent(s, -60, 71, 40)
    wires(s, 176, [8, 62], x1=92)
    # The main switch: brass blades on a porcelain slab, over the seat of the key that folds the console.
    white = Mat(0x918b7a, 0, 0.8, 0, dirt=0.4)
    s.slab(s.rect(78, 1.5, 141, LIP + 18.5, 3), 12, 18, 2.2, white)
    s.slab(s.rect(80.8, LIP + 1.4, 119.2, LIP + 16.6, 2), 18, 13, 1.4, COAL)
    for y in (7.0, 13.6):
        s.slab(s.rect(85, y - 2.8, 93, y + 2.8, 0.8), 17, 20, 1.0, OLDB)
        s.slab(s.rect(115, y - 2.8, 122, y + 2.8, 0.8), 17, 20, 1.0, OLDB)
        s.slab(s.rect(87, y - 1.4, 129, y + 1.4, 0.6), 20, 22.6, 0.8, BRAS)
        s.bolt(89, y, 1.6, 1.0, BRAS, kind='slot')
    s.slab(s.rect(126, 3.6, 134.5, 17, 2.4), 22, 30, 3.4, COAL)
    s.screw(131, 27, 2.2, OLDB)
    s.rub(130, 20, 9, 5, 0.3)
    kit.save('deck_r', s)


def card(kit):
    s = Board(CW, CH, 31)
    W, H = CW, CH
    s.body([(2, 44), (2, 34), (14, 34), (14, 10), (W + 60, 10), (W + 60, H + 40), (2, H + 40)], 17)
    s.glazing(38, 44, 452, 174, 17, rim=7)
    column(s, 4.5, 28.5, 45, H - 2, 15)
    cornice(s, 13, W + 60, 6, 16, 16)
    # A brass shoe on its end, over the end of the deck.
    s.slab(s.rect(11, 4, 24, 25, 1), 16, 24, 2.0, BRAS)
    s.groove(np.maximum(np.abs(s.y - 18.5), np.abs(s.x - 17.5) - 5.5), 0.6, 1.2)
    s.screw(17.5, 11, 1.9, OLDB)
    s.enamel(48, 9, 108, 33, 19, '부대', 15, [(108, 9, 4.6), (48, 33, 3.6)])
    s.slip(158, 9, 254, 36, 19, ['배전반 3호'], 23)
    # A plate off another cabinet, over a hole nobody needs.
    d = s.rect(286, 18, 336, 35, 1)
    s.slab(d, 17, 18.6, 0.8, Mat(0x5c6450, 0, 0.4, 0.8))
    for x in (290, 332):
        s.screw(x, 26.5, 1.8, OLDB)
    # Three fuses; one bridged with wire.
    for x, k in ((374, 0), (402, 1), (430, 2)):
        d = s.circle(x, 26, 10)
        s.lay(s.cover(d), 17 + 5 * np.sin(np.clip(-d / 3.4, 0, 1) * np.pi / 2), CHINA)
        if k == 1:
            s.slab(s.circle(x, 26, 6), 22, 17, 2, HOLE)
            s.slab(s.rect(x - 7.6, 24.6, x - 5, 27.4, .4), 22, 24, 0.8, OLDB)
            s.slab(s.rect(x + 5, 24.6, x + 7.6, 27.4, .4), 22, 24, 0.8, OLDB)
            s.tube([(x - 6, 26), (x - 2, 23.4), (x + 1.5, 27.4), (x + 6, 26)], 0.8, 23, Mat(0xb06a34, 0.7, 0.6, 0))
        else:
            s.slab(s.circle(x, 26, 6), 22, 26, 1.6, CHINA)
            s.slab(s.circle(x, 26, 3), 26, 24.4, 1.0, BRAS)
    s.mend(459, 181, -1, -1, 20.5)
    s.flake(338, 33, 2.6)
    s.flake(111, 33, 1.8)
    s.rub(22, 30, 9, 7, 0.3)
    kit.save('card', s, dirt=0.9)

    s = Board(14, CH, 32)
    s.slab(s.poly([(-40, 12), (4, 12), (4, 26), (12, 26), (12, H + 40), (-40, H + 40)], 0.8), 0, 17, 5, LACQ)
    cornice(s, -40, 7, 6, 16, 16)
    kit.save('end', s)


def pod(kit):
    s = Board(PW, PH, 41)
    W, H = PW, PH
    half = [(3, H + 30), (3, 46), (13, 46), (13, 36), (25, 36), (25, 26), (188, 26), (188, 22), (202, 22), (202, 18.5)]
    s.body(half + [(W - x, y) for x, y in half[::-1]], 21, LACQ2)
    s.glazing(223, 39, 417, 71, 21, rim=6)
    for x0, x1, word, k in ((33, 194, '전력', 1), (446, 607, '보급', 0)):
        s.glazing(x0, 46, x1, 72, 21, rim=4.5, m=BAKE)
        m = (x0 + x1) / 2
        for y in (33.6, 38.0):
            s.slab(s.rect(x0 + 4, y - 1.1, x1 - 4, y + 1.1, 1), 21, 23.4, 1.0, OLDB)
        s.enamel(m - 30, 23, m + 30, 42, 22, word, 13, [(m + (30 if k else -30), 42 - 19 * k, 3.8)])
    cornice(s, 214, W - 214, 16.5, 24.5, 21)
    s.slab(s.rect(232, 27.4, W - 232, 30.0, 1), 21, 24.4, 1.2, BRAS)
    for x in (207, W - 207):
        c = s.fluted(x - 9, 18, x + 9, H + 9, 20, 3, 2.6, BAKE, up=0.7)
        s.marble(c, a=0.35)
        s.turned(x, [(6.2, 0.5), (7.0, 2.8), (8.8, 3.8), (10.4, 3.0), (11.4, 2.4), (12.4, 2.4), (12.6, 7.8), (15, 7.8)], 20, BRAS)
        s.slab(s.rect(x - 11, 14, x + 11, 22, 1), 21, 31, 2, BRAS)
        s.groove(np.maximum(np.abs(s.y - 18), np.abs(s.x - x) - 10), 0.6, 1.2)
    for x in (11.5, W - 11.5):
        s.screw(x, 60, 2.4, OLDB)
    kit.save('pod', s)


def powers(kit):
    for name in ('mount', 'mount_sw', 'rail'):
        s = Board(112, 62, 51 + len(name))
        d = s.rect(98, -20, 140, 90)
        s.slab(d, 0, 8, 2.4, WOOD)
        s.grain(s.cover(d), True)
        s.twine([(105.5, -20), (105.5, 82)], 1.8, 8, 12.4)
        s.knob(105.5, 31, 5.4, 8)
        if name == 'rail':
            kit.save(name, s)
            continue
        sw = name == 'mount_sw'
        f = s.poly([(1, 9), (4.5, 9), (4.5, 5), (9, 5), (9, 1.5), (92, 1.5), (92, 5), (98, 5), (98, 57), (92, 57), (92, 60.5), (9, 60.5), (9, 57), (4.5, 57), (4.5, 53), (1, 53)], 0.6)
        s.slab(f, 5, 15, 3.2, BAKE if not sw else Mat(0x94261b, 0, 0.75, 0.2, dirt=0.5))
        if not sw:
            s.marble(s.cover(f), a=0.45)
            s.tint(s.cover(np.abs(f + 0.9) - 0.6) * 0.6, 0x8a5a34)
        else:
            s.tint(s.cover(np.abs(f + 1.3) - 0.7) * 0.85, 0xd2c39a)
        s.slab(s.rect(7.4, 5.4, 98.6 - 0, 56.6, 1.4), 15, 16.4, 0.8, BRAS)
        s.slab(s.rect(8.8, 6.8, 97.2, 55.2, 1), 16.4, 8, 2.0, COAL)
        s.slab(s.rect(10, 8, 96, 54, 0.6), 8, 8, 1, GLAZE)
        kit.save(name, s)
    s = Board(112, 12, 52)
    d = s.rect(98, 3, 140, 40)
    s.slab(d, 0, 8, 2.4, WOOD)
    s.slab(s.rect(94, 1, 140, 8, 1), 6, 13, 2, BRAS)
    kit.save('rack', s)


def small(kit):
    # ---- rims round pictures: at rest, lit, pressed in ----
    for name, z0, z1, m in (('rim', 0, 5.0, OLDB), ('rim_on', 0, 6.0, Mat(0xf0b840, 0.55, 0.6, 0, dirt=0.1)), ('rim_in', 3, -1.5, OLDB)):
        w, h = 164, 134
        s = Board(w, h, 61)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 1.6), z0, z1, 2.6 if z1 < 0 else 1.5, m)
        hole = s.rect(3.9, 3.9, w - 3.9, h - 3.9, 0.4)
        for x in (0, w):
            for y in (0, h):
                hole = np.maximum(hole, -s.rect(x - 8, y - 8, x + 8, y + 8, 0.3))
        s.slab(hole, z1, z1 - 3.0, 1.0, COAL)
        rgb, a = s.render(wear=0.5, dirt=0.7, light=1.12 if z1 > 0 else 0.85)
        o = 1 - np.clip((hole + 0.6) * S + 0.5, 0, 1)
        d = np.minimum(np.minimum(s.x - 4.4, w - 4.4 - s.x) * 1.4, np.minimum((s.y - 4.4) * (0.8 if z1 > 0 else 0.4), (h - 4.4 - s.y) * 2))
        dim = 0.62 * np.exp(-np.clip(d, 0, None) / 1.8)
        kit.keep(name, rgb * (1 - o[..., None]), a * (1 - o) + dim * o)
    # ---- a push button, up and pressed; blank covers; a key; the bar across the top ----
    for name, w, h, z, seed in (('btn', 116, 72, 9.0, 81), ('btn_in', 116, 72, -4.0, 81), ('key', 170, 34, 7.0, 82), ('key_in', 170, 34, -3.0, 82)):
        s = Board(w, h, seed)
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 3.4), 0, 1.0, 0.8, OLDB)
        up = s.rect(1.7, 1.7, w - 1.7, h - 1.7, 3)
        if z > 0:
            s.slab(up, 0, z * 0.6, 1.4, BUTTON)
            s.slab(up + 2.4, z * 0.6, z, 3.0, BUTTON)
            s.H -= 1.0 * np.clip((-up - 5) / 14, 0, 1)
            s.tint(s.cover(np.abs(up + 2.2) - 0.5) * 0.7, 0x8a5a34)
        else:
            s.slab(up, 1.0, z, 2.6, COAL)
        s.marble(s.cover(up), a=0.4 if z > 0 else 0.12, low=0.3)
        kit.save(name, s, dirt=0.5, light=1.1 if z > 0 else 0.8)
    for i, name in enumerate(('blank', 'blank_b')):
        w, h = 116, 72
        s = Board(w, h, 87 + i)
        d = s.rect(0.6, 0.6, w - .6, h - .6, 1.6)
        s.slab(d, 0, 3.0, 1.6, COAL)
        s.marble(s.cover(d), a=0.32)
        if i:
            s.slab(d + 9, 3.0, 4.4, 1.0, COAL)
            s.marble(s.cover(d + 9), a=0.32)
            for x, y in ((6, 6), (w - 6, 6), (6, h - 6), (w - 6, h - 6)):
                s.screw(x, y, 1.9, OLDB)
        else:
            # Jacks of the old exchange.
            for x in (17, 37, 79, 99):
                for y in (19, 53):
                    s.slab(s.circle(x, y, 4.6), 3, 4.4, 0.8, Mat(0x5e4a28, 0.6, 0.4, 0))
                    s.slab(s.circle(x, y, 3.0), 4.4, -3, 1.4, HOLE)
            p = s.bezier((79, 19), (85, 19), (89, 21), (89, 29), 10) + s.bezier((89, 43), (89, 51), (93, 53), (99, 53), 10)
            s.cord(p, 2.0, 6, light=0x7a5a38, m=Mat(0x4a2a1c, 0, 0.12, 0))
            for x, y in ((79, 19), (99, 53)):
                s.slab(s.circle(x, y, 3.8), 5, 10, 2.4, COAL)
        kit.save(name, s, light=1.05)
    w, h = 760, 40
    s = Board(w, h, 71)
    pts = [(1, -9), (1, 25), (7, 25), (7, 32), (15, 32), (15, h - 1)]
    s.body(pts + [(w - x, y) for x, y in pts[::-1]], 11, trim=0)
    s.slab(s.rect(12, 6, w - 12, h - 8, 1), 11, 12.4, 0.8, BRAS)
    s.slab(s.rect(13.2, 8, w - 13.2, h - 9.4, 0.8), 12.4, 5, 2.0, GLAZE)
    kit.save('plate', s)


def console(out):
    return Kit('korea', out, **MEASURES)


STAGES = dict(map=the_map, lead=lead, deck=decks, card=card, pod=pod, powers=powers, small=small)

if __name__ == '__main__':
    kit = console(sys.argv[1])
    for f in STAGES.values():
        f(kit)
    kit.pack()
