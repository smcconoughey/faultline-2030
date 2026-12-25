# The Ashfall Front console, welded up in a chop shop: python3 ashfall.py <out>
# FL_STENCIL names the stencil face (Saira Stencil One, OFL). FL_PARTS=<dir> also saves single parts.
import os
import sys

import cv2

from kit import Kit
from steel import *

F = os.environ.get('FL_STENCIL', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'fonts/SairaStencilOne.ttf'))
LIP, DECK = 24, 160
STYLE = dict(
    map_size=(264, 292), map_glass=(16, 70, 228, 282), map_keys=(7, 28, 219, 56),
    card_size=(466, 188), card_glass=(42, 46, 450, 176),
    lip=(LIP,), well=(19, 25, 19, 152),
    # This faction has no power to read. Its place is a point on the knob: the game takes clicks round all three.
    pod_size=(470, 78), pod_sink=(23,), pod_at=(0.5,),
    pod_power=(441, 41, 441, 41), pod_money=(38, 17, 238, 48), pod_supply=(267, 28, 415, 54),
    meter='strip', scan=(0,),
    text=0xf5ecd8, dim=0xc6b796, line=0x6e573c, gold=0xffc23c, good=0x9ccf5c, warn=0xeba13c, bad=0xee5a3c,
    glass=0x0d0b09, name=0x8cc6cf,
)


class M(Mat):
    def __init__(self, col, metal=0.0, gloss=0.2, chips=1.0, dirt=1.0, rust=0.0, under=0x8b826e, fade=0.0):
        super().__init__(col, metal, gloss, chips, 0.0, dirt)
        self.rust, self.under, self.fade = rust, hexc(under), fade


BLUE = M(0x507886, 0, 0.20, rust=0.50, under=0xa39a84, fade=0.75)
OCHRE = M(0x9c6722, 0, 0.18, rust=0.52, under=0x6d3322, fade=0.40)
SLATE = M(0x40535f, 0, 0.20, rust=0.46, under=0x8f8a7c, fade=0.45)
OXIDE = M(0x72301f, 0, 0.16, rust=0.55, under=0x9a917d, fade=0.16)
TIN = M(0x86867c, 0.45, 0.36, rust=0.72, under=0x6b6a63, fade=0.2)
IRON = M(0x54392a, 0.15, 0.24, rust=0.95, under=0x3c2a20)
REBAR = M(0x66432e, 0.30, 0.34, rust=0.62, under=0x3c2a20)
WELD = M(0x5f5a54, 0.70, 0.55, 0.0, rust=0.30)
CHROME = M(0x9a9c98, 0.92, 0.80, 0.3, rust=0.38, under=0x6a5a40)
ALU = M(0x8e8f8c, 0.85, 0.70, 0.0)
LEAD = M(0x7c7e7e, 0.60, 0.40, 0.0)
BLACK = M(0x201f1e, 0.0, 0.55, 0.5, rust=0.0, under=0x4e4a44)
SOOT = M(0x15120f, 0.0, 0.25, 0.0, dirt=0.5)
GLASS = M(0x0d0b09, 0.0, 0.35, 0.0, dirt=0.0)
HOLE = M(0x060504, 0.0, 0.1, 0.0, dirt=0.3)
TAPE = M(0x85867f, 0.22, 0.46, 0.0, dirt=1.0)
GUM = M(0x1d1c1b, 0.0, 0.58, 0.0, dirt=1.2)
PACK = M(0x7f5a2c, 0.0, 0.62, 0.0, dirt=0.8)
NUMBER = M(0x9a917a, 0.0, 0.25, 0.8, dirt=1.1, rust=0.30, under=0x6a5a44, fade=0.2)
SACK = M(0x927a52, 0.0, 0.04, 0.0, dirt=1.0)
YELLOW = M(0xa87c1e, 0.0, 0.34, 0.8, dirt=1.3, under=0x5a4718, fade=0.35)
IVORY = M(0x85795c, 0.0, 0.40, 0.2, dirt=1.4)
BOARD = M(0x2a3b2c, 0.0, 0.40, 0.0, dirt=1.0)
CHIP = M(0x191a1c, 0.0, 0.45, 0.0, dirt=0.6)
GOLD = M(0x8a7038, 0.7, 0.5, 0.0, dirt=0.8)
PROP = M(0xa04a22, 0.0, 0.55, 0.0, dirt=0.9)
PLASTIC = M(0x2d2a27, 0.0, 0.42, 0.8, rust=0.0, under=0x6a6152)
W_RED, W_BLU, W_YEL, W_GRN, W_BLK, W_WHT, W_ORG = (M(c, 0.0, 0.55, 0.0, dirt=0.7) for c in
    (0x82261d, 0x2f5270, 0xa07f2a, 0x3b6238, 0x1d1c1b, 0x8f8876, 0x99541f))
DARK = M(0x3b3835, 0.6, 0.4, 0.0)
KEYS = ('metal', 'gloss', 'chips', 'dirt', 'rust', 'fade')


class Junk(Sheet):
    def __init__(self, w, h, seed=1, wrap=False):
        super().__init__(w, h, seed, wrap)
        z = lambda *a: np.zeros(self.shape + a, np.float32)
        self.rust, self.fade, self.rot, self.soot = z(), z(), z(), z()
        self.under, self.emit = z(3), z(3)

    def fbm(self, first, octaves=4):
        if self.wrap:
            return super().fbm(first, octaves)
        h, w = self.shape
        out, amp, tot = np.zeros(self.shape, np.float32), 1.0, 0.0
        for o in range(octaves):
            s = max(first * S / 2 ** o, 0.6)
            k = max(1, int(s / 3))
            n = self.rng.standard_normal((h // k + 3, w // k + 3)).astype(np.float32)
            n = cv2.GaussianBlur(n, (0, 0), s / k / 2.2)
            if k > 1:
                n = cv2.resize(n, None, fx=k, fy=k, interpolation=cv2.INTER_CUBIC)
            n = n[:h, :w]
            out += amp * n / (n.std() + 1e-6)
            tot += amp * amp
            amp *= 0.6
        return np.clip(0.5 + out / np.sqrt(tot) * 0.2, 0, 1)

    # ---- laying, whole or in a window ----
    def on(self, w, c, height, m, solid=True):
        self.H[w] += (height - self.H[w]) * c
        c3 = c[..., None]
        self.col[w] += (m.col - self.col[w]) * c3
        self.under[w] += (m.under - self.under[w]) * c3
        for k in KEYS:
            a = getattr(self, k)
            a[w] += (getattr(m, k) - a[w]) * c
        self.ink[w] *= 1 - c3
        for a in (self.rot, self.soot, self.worn, self.extra):
            a[w] *= 1 - c
        if solid:
            self.A[w] = np.maximum(self.A[w], c)

    def lay(self, cover, height, m, solid=True):
        self.on(np.s_[:, :], cover, height, m, solid)

    def part(self, w, d, z0, z1, bevel, m, height=None):
        c = np.clip(0.5 - d * S, 0, 1) * (self.A[w] > 0.5)
        if height is None:
            height = z0 + (z1 - z0) * np.sin(np.clip(-d / bevel, 0, 1) * np.pi / 2)
        self.on(w, c, height, m, False)

    def span(self, x0, y0, x1, y1):
        f = lambda v, n: int(np.clip(round(v * S), 0, n))
        h, w = self.shape
        return np.s_[f(y0, h):f(y1, h), f(x0, w):f(x1, w)]

    def turned(self, cx, cy, deg):
        c, s = np.cos(np.radians(deg)), np.sin(np.radians(deg))
        x, y = self.x - cx, self.y - cy
        return x * c + y * s, y * c - x * s

    def box(self, cx, cy, w, h, r=0.0, deg=0.0):
        x, y = self.turned(cx, cy, deg)
        dx, dy = np.abs(x) - w / 2 + r, np.abs(y) - h / 2 + r
        return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - r

    def stroke(self, pts, r):
        """Distance to a line, way along it and side of it, in the smallest window."""
        p, m = np.asarray(pts, np.float32), r + 1.5
        w = self.span(p[:, 0].min() - m, p[:, 1].min() - m, p[:, 0].max() + m, p[:, 1].max() + m)
        X, Y = self.x[w], self.y[w]
        d, al, sd = np.full(X.shape, 1e3, np.float32), np.zeros(X.shape, np.float32), np.zeros(X.shape, np.float32)
        run, oy, ox = 0.0, w[0].start, w[1].start
        for (ax, ay), (bx, by) in zip(p[:-1], p[1:]):
            ex, ey = bx - ax, by - ay
            ln = float(np.hypot(ex, ey)) + 1e-9
            q = self.span(min(ax, bx) - m, min(ay, by) - m, max(ax, bx) + m, max(ay, by) + m)
            q = np.s_[max(0, q[0].start - oy):q[0].stop - oy, max(0, q[1].start - ox):q[1].stop - ox]
            x, y = X[q] - ax, Y[q] - ay
            t = np.clip((x * ex + y * ey) / (ln * ln), 0, 1)
            e = np.hypot(x - ex * t, y - ey * t)
            near = e < d[q]
            d[q] = np.where(near, e, d[q])
            al[q] = np.where(near, run + t * ln, al[q])
            sd[q] = np.where(near, (x * ey - y * ex) / ln, sd[q])
            run += ln
        return w, d, al, sd, run

    def curve(self, *p, n=24):
        """A soft line through all points."""
        p = np.array([p[0], *p, p[-1]], np.float32)
        out = []
        for a, b, c, d in zip(p[:-3], p[1:-2], p[2:-1], p[3:]):
            t = np.linspace(0, 1, n, endpoint=False)[:, None]
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3))
        return np.vstack([*out, p[-1:]])

    def waver(self, x, step, seed=0):
        """Noise along one line, -1 to 1."""
        r = np.random.default_rng(977 + seed).uniform(-1, 1, 4096)
        u = np.asarray(x) / step + 1000
        i = np.floor(u).astype(int)
        return r[i % 4096] * (1 - ease(u - i)) + r[(i + 1) % 4096] * ease(u - i)

    # ---- what a chop shop has lying about ----
    def wire(self, pts, r, z, m, ribs=0.0, every=3.0, depth=0.5, slant=0.0, over=True):
        w, d, al, sd, ln = self.stroke(pts, r)
        zz = z if np.isscalar(z) else np.interp(al, np.linspace(0, ln, len(z)), z)
        h = zz + np.sqrt(np.maximum(r * r - d * d, 0))
        c = np.clip(0.5 - (d - r) * S, 0, 1)
        if over:
            c = c * np.clip((zz + r * 0.5 - self.H[w]) * 1.5 + 0.5, 0, 1)
        if ribs:
            h = h + depth * np.clip(np.sin((al + sd * slant) * 2 * np.pi / every) * 1.6, -1, 1) * np.clip(1.3 - d / r, 0, 1)
        self.on(w, c, h, m)

    def rope(self, pts, mats, r, R, pitch, z, phase=0.0):
        """Wires twisted together."""
        p = np.asarray(pts, np.float32)
        s = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
        t = np.linspace(0, s[-1], max(8, int(s[-1] / 1.6)))
        q = np.c_[np.interp(t, s, p[:, 0]), np.interp(t, s, p[:, 1])]
        g = np.gradient(q, axis=0)
        g /= np.hypot(*g.T)[:, None] + 1e-9
        for i, m in enumerate(mats):
            a = phase + t * 2 * np.pi / pitch + i * 2 * np.pi / len(mats)
            off = R * np.sin(a) * (1 + 0.25 * self.waver(t, 11, i))
            self.wire(np.c_[q[:, 0] - g[:, 1] * off, q[:, 1] + g[:, 0] * off], r, z + R * np.cos(a), m)

    def rebar(self, pts, r=3.3, z=14.0, m=REBAR):
        self.wire(pts, r, z, m, ribs=1, every=3.24, depth=0.55, slant=0.7)

    def weld(self, pts, r=3.2, seed=0, burn=1.0):
        """A fat uneven bead, the paint beside it burnt."""
        w, d, al, sd, ln = self.stroke(pts, r * 5)
        on = self.A[w]
        self.soot[w] = np.maximum(self.soot[w], burn * 0.62 * np.exp(-(d / (r * 2.1)) ** 2) * on)
        self.rot[w] = np.maximum(self.rot[w], burn * 0.42 * np.exp(-(d / (r * 1.7)) ** 2) * on)
        rr = r * (0.94 + 0.26 * self.waver(al, 9, seed))
        dd = np.abs(sd + 0.5 * self.waver(al, 13, seed + 5))
        dd = np.where(d > np.abs(sd) + 0.2, d, dd)
        u = (al + 0.42 * dd * dd / r + 0.8 * self.waver(al, 5, seed + 9)) / 2.9
        coin = 1 - (u % 1) ** 2
        k = np.sqrt(np.clip(1 - (dd / rr) ** 2, 0, 1))
        base = nd.gaussian_filter(nd.maximum_filter(self.H[w], int(r * 2.4 * S)), 2.0 * S) if self.H[w].size else self.H[w]
        self.on(w, np.clip(0.5 - (dd - rr) * S, 0, 1) * on, base + k * r * 0.72 * (0.62 + 0.50 * coin), WELD, False)
        p = np.asarray(pts, np.float32)
        for _ in range(int(ln / 13)):
            i = self.rng.integers(len(p))
            self.bead(p[i, 0] + self.rng.normal(0, r * 2.4), p[i, 1] + self.rng.normal(0, r * 2.4), self.rng.uniform(0.5, 1.0))

    def bead(self, x, y, r, m=WELD):
        w = self.span(x - r - 1, y - r - 1, x + r + 1, y + r + 1)
        if self.H[w].size:
            d = np.hypot(self.x[w] - x, self.y[w] - y)
            self.on(w, np.clip(0.5 - (d - r) * S, 0, 1) * self.A[w], float(np.median(self.H[w])) + np.sqrt(np.maximum(r * r - d * d, 0)), m, False)

    def tape(self, a, b, wide, m=TAPE, seed=0, lift=0.5):
        w, d, al, sd, ln = self.stroke([a, b], wide * 0.75)
        rag = 1.5 * self.waver(sd, 1.3, seed) + 1.1 * self.waver(sd, 3.7, seed + 1)
        px, py = self.x[w] - a[0], self.y[w] - a[1]
        ex, ey = (b[0] - a[0]) / ln, (b[1] - a[1]) / ln
        t, side = px * ex + py * ey, px * ey - py * ex
        half = wide / 2 + 0.25 * self.waver(t, 7, seed + 2)
        e = np.maximum(np.maximum(-t + rag, t - ln - rag), np.abs(side) - half)
        c = np.clip(0.5 - e * S, 0, 1)
        flat = nd.gaussian_filter(np.maximum(self.H[w], nd.maximum_filter(self.H[w], 3) - 1), 1.5 * S)
        fold = 0.45 * np.abs(self.waver(t + 0.35 * side, 2.6, seed + 3)) ** 2 + 0.3 * self.waver(t * 0.7 - side * 0.5, 5, seed + 4)
        self.on(w, c, np.maximum(flat, self.H[w] * 0.5 + flat * 0.5) + lift + fold, m)
        self.soot[w] = np.maximum(self.soot[w], c * 0.55 * np.exp(-np.clip(-e, 0, None) / 0.8))
        self.soot[w] = np.maximum(self.soot[w], c * 0.3 * np.clip(self.waver(t + 0.2 * side, 6, seed + 6), 0, 1))

    def tie(self, x, y, deg, ln, m=W_BLK, tail=9.0, wide=2.8, drilled=False):
        """A cable tie across something, its head and cut tail."""
        c, s = np.cos(np.radians(deg)), np.sin(np.radians(deg))
        a, b = (x - c * ln / 2, y - s * ln / 2), (x + c * ln / 2, y + s * ln / 2)
        if drilled:
            for q in (a, b):
                self.rot += 0.5 * np.exp(-((self.x - q[0]) ** 2 + (self.y - q[1]) ** 2) / 14)
                self.lay(self.cover(self.circle(*q, 2.6)), 6 + 0 * self.x, HOLE, False)
        w, d, al, sd, _ = self.stroke([a, b], wide)
        top = nd.maximum_filter(self.H[w], 5)
        self.on(w, np.clip(0.5 - (d - wide / 2) * S, 0, 1), nd.gaussian_filter(top, S) + 0.9 + 0.25 * np.sin(al * 7), m)
        top = float(self.H[w].max()) if self.H[w].size else 10.0
        self.wire([b, (b[0] + c * tail * 0.6 - s * tail * 0.5, b[1] + s * tail * 0.6 + c * tail * 0.5)], wide * 0.36, top - 1, m)
        d = self.box(b[0], b[1], 5.4, 5.0, 0.8, deg)
        self.lay(self.cover(d), top + 1.2 + 0.0 * d, m)
        self.lay(self.cover(self.box(b[0], b[1], 1.8, 3.0, 0.2, deg)), top + 0.2 + 0.0 * d, HOLE)

    def hole(self, x, y, r, z=None):
        """A bullet hole: the sheet torn outward, rust running from it."""
        a = np.arctan2(self.y - y, self.x - x)
        d = np.hypot(self.x - x, self.y - y) + 0.5 * np.sin(a * 5 + x) * (r / 3)
        self.H += r * 0.5 * np.exp(-((d - r * 1.25) / (r * 0.45)) ** 2) * self.A
        self.worn += 0.9 * np.exp(-((d - r * 1.2) / (r * 0.5)) ** 2)
        self.rot += 0.35 * np.exp(-(d / (r * 2.6)) ** 2)
        self.lay(self.cover(d - r), 2 + 0 * d, HOLE, False)
        self.drip(x, y + r, 16, r * 0.8)

    def bolt(self, x, y, r=3.0, z=2.2, m=CHROME):
        """A hexagon nut on a washer."""
        w = self.span(x - r * 2, y - r * 2, x + r * 2, y + r * 2)
        d = np.hypot(self.x[w] - x, self.y[w] - y)
        a = np.arctan2(self.y[w] - y, self.x[w] - x) + self.rng.uniform(0, 1)
        q = d * np.cos((a % (np.pi / 3)) - np.pi / 6)
        base = float(np.median(self.H[w]))
        self.part(w, d - r * 1.5, base, base + 0.7, 0.6, DARK)
        self.part(w, q - r * 0.9, base + 0.4, base + z, 0.8, m)
        self.part(w, d - r * 0.45, base + z, base + z + 0.9, 0.6, DARK)

    def drip(self, x, y, ln, wide, a=0.5):
        k = np.exp(-((self.x - x - 0.4 * np.sin(self.y * 0.4)) / wide) ** 2) * ramp(self.y, y - 1, y + 2) * (1 - ramp(self.y, y, y + ln))
        self.rot += a * k * 0.55

    def screw(self, x, y, r=2.6, washer=True):
        """A roofing screw on its rubber washer."""
        w = self.span(x - r * 2, y - r * 2, x + r * 2, y + r * 2)
        d = np.hypot(self.x[w] - x, self.y[w] - y)
        base = float(np.median(self.H[w])) + 0.8
        if washer:
            self.part(w, d - r * 1.55, base, base + 0.7, 0.8, W_BLK)
        a = np.arctan2(self.y[w] - y, self.x[w] - x) + self.rng.uniform(0, 1)
        q = d * np.cos((a % (np.pi / 3)) - np.pi / 6)
        self.part(w, q - r * 0.86, base + 0.4, base + 2.4, 0.8, REBAR)
        self.rot[w] += 0.12

    def brush(self, lines, wide, col, a=0.9, dry=0.5, seed=0):
        """Hand painted strokes, thick where the brush came down, dry where it left."""
        k = 4
        im = np.zeros((self.shape[0] * k // S, self.shape[1] * k // S), np.uint8)
        for j, l in enumerate(lines):
            p = self.curve(*l, n=30) if len(l) > 2 else np.linspace(l[0], l[1], 30)
            for i, (x, y) in enumerate(p):
                t = i / len(p)
                r = wide / 2 * (1.12 - 0.35 * t + 0.16 * float(self.waver(i, 6, seed + j)))
                v = 255 if t < 1 - dry else int(255 * (1 - 0.75 * (t - 1 + dry) / dry))
                cv2.circle(im, (int(x * k * 16), int(y * k * 16)), int(r * k * 16), v, -1, cv2.LINE_AA, 4)
        m = cv2.resize(im, (self.shape[1], self.shape[0]), interpolation=cv2.INTER_AREA).astype(np.float32) / 255
        n = self.fbm(3, 3)
        self.paint(m * ramp(m * 0.9 + n * 0.8, 0.62, 0.86), col, a)

    def cracks(self, x, y, n, reach, a=0.5, lo=0.0, hi=2 * np.pi, clip=None):
        """Broken glass, from one blow."""
        k, r = 4, self.rng
        im = np.zeros((self.shape[0] * k // S, self.shape[1] * k // S), np.uint8)
        P = lambda p: (int(p[0] * k * 16), int(p[1] * k * 16))
        rays = []
        for g in np.linspace(lo, hi, n, endpoint=hi - lo < 6) + r.normal(0, 0.12, n):
            p, ln, line = np.array([x, y], float), reach * r.uniform(0.45, 1.0), []
            for i in range(9):
                g += r.normal(0, 0.10)
                q = p + np.array([np.cos(g), np.sin(g)]) * ln / 9
                cv2.line(im, P(p), P(q), int(235 * (1 - i / 11)), 2 if i < 3 else 1, cv2.LINE_AA, 4)
                p = q
                line.append(p)
            rays.append(line)
        for u, v in zip(rays, rays[1:]):
            for i in (1, 3, 6):
                if r.random() < 0.6 and np.hypot(*(u[i] - v[i])) < reach * 0.45:
                    cv2.line(im, P(u[i]), P(v[i]), 150, 1, cv2.LINE_AA, 4)
        m = cv2.resize(im, (self.shape[1], self.shape[0]), interpolation=cv2.INTER_AREA).astype(np.float32) / 255
        if clip is not None:
            m = m * self.cover(clip)
        self.paint(np.clip(m * 1.6, 0, 1), 0x9aa09a, a)
        self.H -= 0.5 * m

    def lamp(self, x, y, r, col):
        d = np.hypot(self.x - x, self.y - y)
        self.emit += (np.exp(-(d / r) ** 2) * 0.9 + 0.22 * np.exp(-(d / (r * 3)) ** 2))[..., None] * hexc(col)

    def waves(self, x0, x1, top, z, m=TIN, pitch=12.0, tall=2.3, slope=0.0, foot=400, wrapped=False):
        """Corrugated roofing, its upper edge seen as a wave."""
        ph = (self.x - x0) * 2 * np.pi / pitch
        wave = np.sin(ph) + 0.12 * np.sin(2 * ph)
        lip = top + slope * (self.x - x0) - 1.5 * wave + 0.6 * self.waver(self.x, 9, 3)
        d = np.maximum(np.maximum(lip - self.y, self.y - foot), np.maximum(x0 - self.x, self.x - x1))
        self.lay(self.cover(d), z + tall * wave + 0.6 * np.clip(1 + d / 2.0, 0, 1), m)
        self.rot += 0.16 * np.clip(-wave, 0, 1) * self.cover(d) + 0.3 * np.exp(-np.clip(self.y - lip, 0, None) / 4) * self.cover(d)

    def sacking(self, w, c, height, al, sd, seed=0):
        """Coarse cloth laid over a shape; al and sd run along its threads."""
        p = 1.9
        u, v = al / p, sd / p
        ov = np.sin(np.pi * u) * np.sin(np.pi * v)
        self.on(w, c, height + 0.5 * ov + 0.15 * np.abs(np.sin(np.pi * u)), SACK)
        shade = 0.13 * self.waver(np.floor(u), 1, seed) + 0.13 * self.waver(np.floor(v), 1, seed + 1) + 0.10 * ov
        self.col[w] *= 1 + (shade * c)[..., None]

    # ---- light ----
    def render(self, wear=1.0, dirt=1.0, light=1.0, grain=0.40):
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        g = lambda a, s: nd.gaussian_filter(a, s * S, mode=md, truncate=3)
        H = np.where(self.A > 0.02, self.H, 0)
        blot, mid, fine, grit = self.fbm(46, 3), self.fbm(15, 3), self.fbm(5, 4), self.fbm(1.4, 2)
        edge = np.clip(H - g(H, 1.3), 0, None) / 0.9 + 0.6 * np.clip(H - g(H, 3.2), 0, None) / 2.4
        edge = np.minimum(edge, 1.4)
        sc = self.scratches(int(self.w * self.h / 420))
        rough = np.clip(self.dirt * 1.4 - 0.4, 0, 1)
        fall = lambda src, n: nd.uniform_filter1d(src, n * S, axis=0, origin=-(n * S // 2 - 1), mode='nearest')
        # Sun first: it takes the colour out in clouds.
        col = self.col * (1 + rough * (0.24 * (blot - 0.5) + 0.10 * grain * (grit - 0.5)))[..., None]
        pale = (self.fade * (0.18 + 0.8 * ramp(blot * 0.55 + mid * 0.45, 0.40, 0.66)))[..., None]
        grey = col.mean(-1, keepdims=True)
        col += (0.55 * grey + 0.45 * col + 0.075 - col) * pale
        # Then rust, from edges, burns, holes and wherever water stood.
        R = 0.95 * (mid - 0.5) + 0.75 * (blot - 0.5) + 0.75 * (fine - 0.5) + edge * 0.30 * (0.3 + fine) + self.rot
        t0 = 0.80 - 0.66 * self.rust + 9 * (self.rust < 0.02)
        t0 = t0 + 0.12 * (1 - wear)
        rust = ramp(R, t0, t0 + 0.05)
        ring = ramp(R, t0 - 0.06, t0 - 0.02) * (1 - rust) * self.chips
        halo = ramp(R, t0 - 0.24, t0 - 0.02) * (1 - rust)
        ink = self.ink[..., 3] * ramp(fine * 0.7 + grit * 0.35 - sc * 0.9 - self.worn * 0.5 - rust * 0.55, 0.10, 0.28)
        col += (self.ink[..., :3] * (0.9 + 0.2 * grit[..., None]) - col) * ink[..., None]
        col += (self.under - col) * (0.85 * ring)[..., None]
        col += (col * 0.62 + hexc(0x6b3418) * 0.34 - col) * (0.55 * halo * (self.rust > 0.02))[..., None]
        old, new = self.fbm(9, 3), self.fbm(3, 3)
        rc = hexc(0x3d2317) + (hexc(0x78401f) - hexc(0x3d2317)) * ramp(old * 0.6 + new * 0.4, 0.36, 0.60)[..., None]
        rc += (hexc(0xa05c2a) - rc) * (0.75 * ramp(new * 0.6 + old * 0.4, 0.56, 0.72))[..., None]
        rc *= (0.86 + 0.28 * grain * grit + 0.14 * (1 - grain))[..., None]
        col += (rc - col) * rust[..., None]
        streak = fall(rust * (self.fbm(1.8, 2) > 0.56), 22) * 0.9 * (1 - rust) * (self.rust > 0.02)
        col += (hexc(0x5a2f18) - col) * np.clip(streak * 1.5, 0, 0.6)[..., None]
        # Hands and boots keep some of it bright.
        k = (self.worn * (0.35 + 1.3 * fine) + np.clip(edge - 0.55, 0, 1) * (0.25 + fine) * 0.55 + 0.35 * sc * (mid > 0.52)) * wear
        bare = ramp(k, 0.46, 0.58) * self.chips * np.clip(self.rust * 6, 0, 1)
        scuff = ramp(k, 0.40, 0.60) * self.chips * (self.rust < 0.02)
        col += (self.under - col) * (scuff * 0.8)[..., None]
        steel = hexc(0x8d8a82) * (0.72 + 0.4 * grit[..., None])
        steel += (hexc(0x7a5233) - steel) * (0.6 * ramp(old, 0.45, 0.65))[..., None]
        col += (steel - col) * bare[..., None]
        metal = self.metal * (1 - 0.9 * rust) * (1 - rust) + bare * 0.75
        gloss = self.gloss * (1 - 0.7 * rust) + (0.55 - self.gloss) * bare
        H = H - 0.42 * rust * self.chips - 0.2 * ring + rust * 0.45 * (new - 0.5) + rough * (0.10 * grain * (grit - 0.5) * (1 - metal) + 0.05 * (fine - 0.5))
        H = H - 0.25 * bare
        far = np.clip(g(H, 7) - H, 0, None) / 9 + np.clip(g(H, 2) - H, 0, None) / 3.2
        ao = np.exp(-1.25 * far) * (1 - self.extra * 0.6)
        lx, ly, lz = -0.42, -0.72, 0.62
        shade = np.zeros(self.shape, np.float32)
        for i in range(1, 14):
            t = i * 0.85
            dy, dx = -ly * t * S, -lx * t * S
            if self.wrap:
                up = nd.shift(H, (dy, dx), order=1, mode='grid-wrap')
                up[:int(dy)] = H[0]
            else:
                up = cv2.warpAffine(H, np.float32([[1, 0, dx], [0, 1, dy]]), (H.shape[1], H.shape[0]), borderMode=cv2.BORDER_REPLICATE)
            shade = np.maximum(shade, np.clip((up - H - t * lz * 1.05) / (0.5 + 0.12 * t), 0, 1))
        shade = g(shade, 0.35)
        run = fall(np.clip(edge - 0.3, 0, 1) * (self.fbm(2.0, 2) > 0.55), 20)
        muck = np.clip((1 - ao) * (0.45 + fine) + run * 0.8 * fine + 0.35 * ramp(blot, 0.52, 0.85), 0, 1) * self.dirt * dirt
        col = col * (1 - 0.58 * muck[..., None]) + hexc(0x4a3826) * 0.32 * muck[..., None]
        stain = 0.55 * ramp(mid * 0.6 + blot * 0.4, 0.50, 0.72) + 0.40 * ramp(fall(self.fbm(1.7, 2), 24), 0.52, 0.66) * ramp(blot, 0.40, 0.62)
        col *= 1 - (stain * 0.62 * rough * dirt)[..., None] * np.array([0.80, 0.92, 1.0], np.float32)
        soot = np.clip(self.soot * (0.65 + 0.7 * fine), 0, 0.85)
        col = col * (1 - soot[..., None]) + hexc(0x17120e) * soot[..., None]
        dust = np.clip((1 - ao) * 1.4 - 0.12, 0, 1) * ramp(self.fbm(14, 3), 0.40, 0.68) * self.dirt * dirt
        col += (hexc(0xab8a58) * (0.8 + 0.3 * grit[..., None]) - col) * (0.46 * dust)[..., None]
        gy, gx = np.gradient(H, 1 / S)
        n = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * n, -gy * n, n
        dif = np.clip(nx * lx + ny * ly + nz * lz, 0, 1)
        hz = lz + 1
        nh = np.clip((nx * lx + ny * ly + nz * hz) / np.sqrt(lx * lx + ly * ly + hz * hz), 0, 1)
        spec = nh ** (6 + 70 * gloss ** 2) * (0.06 + gloss * 0.75) * (1 - 0.7 * muck) * (1 - soot)
        sky = 0.5 - 0.5 * ny
        env = ramp(sky, 0.35, 0.95)
        lit = 1 - shade * 0.82
        # Low sun: warm where it falls, cooler in the shade.
        warm = np.array([1.05, 1.0, 0.92], np.float32)
        out = col * (((0.34 + 0.26 * sky) * ao)[..., None] * np.array([0.96, 1.0, 1.05], np.float32)
                     + (1.02 * dif * lit * (0.35 + 0.65 * ao))[..., None] * warm) * (1 - 0.35 * metal[..., None])
        tint = 0.35 + (col - 0.35) * 0.8
        out += (spec * lit)[..., None] * (1 + (tint * 1.6 - 1) * metal[..., None]) * 0.72
        out += (metal * (0.10 + 0.55 * env) * ao * (0.35 + 0.65 * lit))[..., None] * tint * 0.75
        out = np.clip(out * light, 0, 1.4) + self.emit
        out = out / (1 + 0.18 * out) * 1.10
        return np.clip(out, 0, 1), self.A.copy()


# ---- things ----
def sheet(s, pts, z, m, bevel=2.4, r=1.2, seed=0, z0=0.0):
    """A piece cut by hand: its edges run out of true."""
    d = s.poly(pts, r) + 0.7 * s.waver(s.x + s.y * 0.6, 17, seed) + 0.35 * s.waver(s.x - s.y * 0.8, 5, seed + 1)
    s.slab(d, z0, z, bevel, m)
    return d


def glass(s, x0, y0, x1, y1, z, edge=9.0, deg=0.0, rim=ALU, r=9.0):
    """A cracked tablet pressed into service as a display."""
    cx, cy, w, h = (x0 + x1) / 2, (y0 + y1) / 2, x1 - x0 + 2 * edge, y1 - y0 + 2 * edge
    d = s.box(cx, cy, w, h, r, deg)
    s.slab(d, z, z + 4.5, 2.2, rim)
    s.slab(d + 1.7, z + 4.0, z + 4.6, 1.0, BLACK)
    s.slab(s.rect(x0 - 1.6, y0 - 1.6, x1 + 1.6, y1 + 1.6, 1.5), z + 4.6, z + 3.2, 1.2, SOOT)
    s.slab(s.rect(x0, y0, x1, y1, 1), z + 3.2, z + 3.2, 1, GLASS)
    return d


def digits(s, x, y, size, col, which, wide=2.6, step=1.0, a=0.88, seed=0, dry=0.45):
    """Loose brush numerals."""
    shapes = {
        4: [[(.84, .06), (.36, .10), (.22, .28), (.60, .44)], [(.60, .44), (.14, .62), (.20, .90), (.88, .92)]],
        2: [[(.12, .02), (.26, .40), (.28, 1.0)], [(.20, .16), (.36, .36), (.66, .34), (.84, .02)]],
        9: [[(.72, .30), (.52, .04), (.20, .16), (.26, .44), (.70, .40)], [(.70, .16), (.78, .60), (.76, 1.0)]],
        5: [[(.50, .10), (.22, .50), (.46, .86), (.78, .56), (.52, .10)]],
        7: [[(.16, .04), (.50, .98)], [(.50, .98), (.86, .02)]],
        1: [[(.42, .02), (.56, .50), (.52, 1.0)]],
    }
    for i, n in enumerate(which):
        ox, oy = x + i * size * 0.72 * step, y
        ln = [[(ox + px * size * 0.80, oy + py * size) for px, py in l] for l in shapes[n]]
        s.brush(ln, wide, col, a, dry, seed + i * 7)


def knob(s, x, y, r, z, m=PLASTIC, cap=CHROME, mark=None):
    a = np.arctan2(s.y - y, s.x - x)
    d = np.hypot(s.x - x, s.y - y)
    s.slab(d - r - 1.6, z, z + 0.8, 1, SOOT)
    s.slab(d - r + 0.35 * np.sin(a * 22), z, z + 6, 2.0, m)
    s.slab(d - r * 0.62, z + 6, z + 6.8, 1.0, cap)
    if mark is not None:
        c, q = np.cos(np.radians(mark)), np.sin(np.radians(mark))
        s.paint(s.cover(s.path([(x + c * r * .2, y + q * r * .2), (x + c * r * .92, y + q * r * .92)])[0] - 0.8), 0xe8dcc0, 0.9)


def board(s, x0, y0, x1, y1, z, deg=0.0, seed=3):
    """A flight controller out of a drone, on its rubber feet."""
    cx, cy, w, h = (x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0
    s.slab(s.box(cx, cy, w, h, 1.6, deg), z, z + 2, 0.7, BOARD)
    X, Y = s.turned(cx, cy, deg)
    tr = np.maximum(np.abs(((X + 0.6 * np.sign(np.sin(Y * 0.9))) % 3.1) - 1.5) - 0.32, np.abs(Y) - h * 0.36)
    s.paint(s.cover(tr) * s.cover(s.box(cx, cy, w - 5, h - 4, 1, deg)), 0x4a5f40, 0.4)
    big = min(w, h) * 0.46
    s.slab(np.maximum(np.abs(X), np.abs(Y)) - big / 2, z + 2, z + 3.6, 0.5, CHIP)
    r = np.random.default_rng(seed)
    along = X if w > h else Y
    side = Y if w > h else X
    L, T = max(w, h), min(w, h)
    for u in np.arange(-L / 2 + 5, L / 2 - 4, 3.6):
        for v in (-T / 2 + 1.7, T / 2 - 1.7):
            s.slab(np.hypot(along - u, side - v) - 0.85, z + 2, z + 3.0, 0.7, GOLD)
    for u in (-L * .36, L * .33, L * .22):
        v = r.uniform(-T * .2, T * .2)
        s.slab(np.maximum(np.abs(along - u) - 1.9, np.abs(side - v) - 1.3), z + 2, z + 3.2, 0.4, CHIP if u < 0 else W_WHT)
    for u in (-L / 2 + 2.2, L / 2 - 2.2):
        s.slab(np.hypot(along - u, side) - 1.5, z + 2, z + 3.4, 0.8, CHROME)


def clamp(s, x, y, z):
    """A battery post in its lead clamp, white with acid."""
    d = np.hypot(s.x - x, s.y - y)
    s.slab(s.box(x + 9, y + 1, 18, 9, 2.5, 14), z, z + 5, 2.4, LEAD)
    s.slab(d - 8.2, z, z + 5.5, 2.6, LEAD)
    s.slab(d - 5.2, z + 5.5, z + 9, 2.0, LEAD)
    s.groove(np.maximum(np.abs(s.y - y - (s.x - x) * .25), 5.5 - (s.x - x)), 0.7, 2.6)
    s.bolt(x + 13, y + 2, 2.7, 2.4, REBAR)
    n = s.fbm(5, 3)
    crust = ramp(n - 0.004 * np.maximum(d - 8, 0) ** 2 + 0.05, 0.46, 0.58) * (d < 16) * (d > 4.4) * s.A
    s.H += crust * (0.7 + 1.2 * s.fbm(1.6, 2))
    s.col += (hexc(0x8fa79b) - s.col) * (crust * 0.75)[..., None]
    s.metal *= 1 - crust


def deck(w, seed, pieces, wrap=False, left=False, right=False):
    s = Junk(w, DECK + LIP, seed, wrap)
    for i, (x0, x1, top, m) in enumerate(pieces):
        lip = LIP + top + 0.7 * s.waver(s.x, 19, seed + i) + 0.4 * s.waver(s.x, 6, seed + i + 3)
        s.slab(np.maximum(lip - s.y, np.maximum(x0 - s.x, s.x - x1)), 0, 13, 2.8, m)
    x0, x1 = (19 if left else -90), (w - 19 if right else w + 90)
    s.slab(s.rect(x0 - 7, LIP + 18.4, x1 + 7, DECK + LIP - 2.0, 1.5) + 0.35 * s.waver(s.x, 24, 4), 13, 15.6, 1.4, IRON)
    s.slab(s.rect(x0 - 3.2, LIP + 21.8, x1 + 3.2, DECK + LIP - 5.4, 1), 15.6, 4, 2.6, IRON)
    s.slab(s.rect(x0, LIP + 24.4, x1, DECK + LIP - 8, 1), 4, 4, 1, GLASS)
    return s


BAR = LIP - 12.0


def legs(s, xs):
    for x in xs:
        s.rebar([(x, BAR), (x + 0.8, LIP + 9)], 3.0, 13.2)
        s.weld([(x - 3.6, LIP + 9.5), (x + 4.4, LIP + 9.2)], 3.0, int(x), 0.8)


# ---- parts ----
def map_set(kit):
    W, H = STYLE['map_size']
    s = Junk(W, H, 21)
    # A bar bent to hang on by, close over a car door with its corner gone, and a strip of oil drum.
    s.rebar(s.curve((19, 32), (22, 12), (34, 5.4), (120, 4.6), (208, 5.0), (222, 8)), 3.4, 3)
    sheet(s, [(-40, 28), (4, 25), (11, 18), (18, 21), (28, 10), (110, 9), (240, 5), (240, 360), (-40, 360)], 15, BLUE, 3.6, 1.6, 2)
    # The swage of the door and its lower fold.
    e = s.y - (20.5 - s.x * 0.028)
    s.H += 1.5 * ramp(e, -1.6, 1.6)
    s.extra = np.maximum(s.extra, 0.5 * np.exp(-((e + 1.4) / 0.9) ** 2) * (s.x < 238))
    sheet(s, [(226, 7), (240, 4.5), (256, 3.5), (261, 13), (260, 108), (263, 178), (260, 360), (226, 360)], 17.5, OCHRE, 3.0, 1.0, 9, 8)
    for y in (106, 214):
        s.H += 2.2 * np.exp(-((s.y - y - (s.x - 250) * 0.03) / 3.0) ** 2) * (s.x > 230)
    s.weld(s.curve((227, 5), (229, 30), (226, 62)), 3.0, 1)
    # Its handle and lock.
    s.slab(s.rect(116, 11, 186, 25, 6), 16.5, 13.5, 2.4, BLUE)
    s.slab(s.rect(121, 13, 164, 21, 4), 14, 22, 3.2, CHROME)
    s.slab(s.circle(174, 17.5, 5.4), 14, 20, 2.0, CHROME)
    s.slab(s.circle(174, 17.5, 3.0), 20, 18.6, 1.0, CHROME)
    s.lay(s.cover(s.box(174, 17.5, 0.9, 4, 0.3, 20)), 16 + 0 * s.x, HOLE)
    s.rub(142, 16.5, 34, 7, 0.32)
    s.rub(60, 12, 40, 5, 0.28)
    s.soot += 0.55 * np.exp(-((s.x - 142) / 30) ** 2 - ((s.y - 23.5) / 5) ** 2) * s.A
    # A number plate: 429 in Eastern Arabic numerals.
    s.slab(s.box(68, 17.6, 54, 14.2, 1.6, -0.9), 16, 17.6, 0.9, NUMBER)
    digits(s, 53.6, 12.8, 10.0, 0x1d1712, (4, 2, 9), 1.9, 1.45, 0.95, 3, 0.12)
    for x in (45, 91):
        s.screw(x, 17.9 - (x - 68) * 0.016, 1.5, False)
    # Behind the keys the door is cut open.
    s.slab(s.rect(4.5, 26, 221.5, 58, 2) + 0.5 * s.waver(s.x, 13, 8), 16.5, 11, 1.6, SOOT)
    d = glass(s, 16, 70, 228, 282, 14, 9.0, -0.35)
    s.cracks(229, 280, 9, 60, 0.75, 2.6, 5.3, d)
    s.cracks(14, 72, 6, 30, 0.6, -0.6, 2.0, d)
    s.tape((203, 62.5), (245, 88), 15, TAPE, 3)
    s.tape((-6, 256), (22, 290), 14, PACK, 13)
    s.hole(251, 44, 2.6)
    s.screw(251, 96, 2.4)
    s.screw(249, 280, 2.4)
    for y in (232, 256):
        s.tie(240, y, 4, 17, W_BLK if y < 250 else W_WHT, 8, drilled=True)
    s.rub(252, 150, 9, 34, 0.24)
    s.drip(252, 214, 40, 2.4, 0.7)
    kit.save('map', s)

    # Every colour of wire that was to be had, on its way under the deck even when that is down.
    s = Junk(56, 200, 22)
    a = [*s.curve((-6, 12), (16, 8), (36, 26), (38, 60), (37, 104)), (37, 215)]
    b = [*s.curve((-6, 22), (10, 24), (24, 40), (30, 70), (31, 104)), (31, 215)]
    s.rope(a, (W_RED, W_YEL, W_GRN), 1.9, 2.0, 26, 8)
    s.rope(b, (W_BLU, W_WHT), 1.7, 1.6, 17, 6)
    s.wire([*s.curve((-6, 6), (22, -1), (47, 18), (46, 62), (45, 104)), (45, 215)], 2.7, 5, W_BLK)
    s.tie(37, 42, -20, 15, W_WHT, 8)
    kit.save('lead', s)


def decks(kit):
    s = deck(480, 11, [(0, 190, -2.0, OCHRE), (190, 284, 4.6, BLUE), (284, 372, 0.6, OXIDE), (372, 480, 2.4, SLATE)], wrap=True)
    for x in (52, 116):
        s.H += 2.0 * np.exp(-((s.x - x) / 2.6) ** 2) * (s.y < LIP + 18)
    e = s.y - LIP - 10
    s.H += 1.3 * ramp(e, -1.2, 1.2) * (s.x > 192) * (s.x < 282) * (s.y < LIP + 18)
    for x, k in ((190, 1), (284, 2), (372, 6), (1.5, 3), (481.5, 3)):
        s.weld(s.curve((x, LIP - 1), (x + 1.4, LIP + 8), (x - 0.6, LIP + 18)), 2.8, k)
    s.rebar([(-9.72, BAR), (489.72, BAR)], 3.3, 14)
    legs(s, (84, 236, 398))
    for m, ph in ((W_RED, 0.0), (W_BLU, 2.4)):
        t = np.arange(-10, 491, 1.5)
        a = t * 2 * np.pi / 60 + ph + 0.9 * np.sin(t * 2 * np.pi / 160 + ph) + 1.1 * np.sin(t * 2 * np.pi / 240)
        s.wire(np.c_[t, BAR + 0.8 * np.sin(t * 2 * np.pi / 96) + (4.4 + 0.8 * np.sin(t * 2 * np.pi / 120 + ph)) * np.sin(a)], 1.3, 14 + 4.6 * np.cos(a), m)
    for x in (150, 262, 330, 452):
        s.screw(x, LIP + 11, 2.2)
    s.rub(236, LIP + 4, 40, 5, 0.3)
    s.rub(398, LIP + 1, 34, 5, 0.3)
    s.rub(60, LIP + 1, 30, 5, 0.26)
    kit.save('deck', s)

    # Left: a grip of sacking on the bar.
    s = deck(176, 13, [(-60, 98, -2.0, OXIDE), (94, 240, 2.0, BLUE)], left=True)
    s.weld(s.curve((96, LIP - 3), (94, LIP + 8), (97, LIP + 18)), 3.0, 4)
    s.rebar(s.curve((26, LIP + 10), (27, LIP - 5), (36, BAR), (90, BAR), (186, BAR)), 3.3, 14)
    s.weld([(22, LIP + 10), (31, LIP + 11)], 3.0, 6, 0.8)
    w, d, al, sd, ln = s.stroke([(52, BAR + 0.5), (130, BAR)], 10)
    R = 7.2 + 0.7 * s.waver(al, 8, 3)
    lap = ((al + sd * 0.8) / 11) % 1
    c = np.clip(0.5 - (np.abs(sd) - R + 0.8 * lap) * S, 0, 1) * (al > 0.05 + 0.8 * np.abs(s.waver(sd, 1.2, 1))) * (al < ln - 0.05 - 0.8 * np.abs(s.waver(sd, 1.2, 2)))
    s.sacking(w, c, 13 + np.sqrt(np.maximum(R * R - sd * sd, 0)) + 1.0 * lap, al + sd * 0.8, sd - al * 0.3, 5)
    s.soot[w] = np.maximum(s.soot[w], c * 0.5 * np.exp(-((al - ln / 2) / 22) ** 2))
    for x in (57, 60, 124):
        s.wire([(x, BAR - 8.4), (x + 2.2, BAR + 8.6)], 0.9, 21, W_BLK if x > 100 else REBAR, over=False)
    s.rebar([(152, BAR), (152.8, LIP + 9)], 3.0, 13.2)
    s.weld([(148, LIP + 11), (157, LIP + 10.6)], 3.0, 8, 0.8)
    s.hole(66, LIP + 10, 2.0)
    s.slab(s.rect(170.6, LIP - 5, 190, LIP + 18.2, 0.6), 13, 16, 1.2, IRON)
    s.screw(173.4, LIP + 3, 1.7, False)
    kit.save('deck_l', s)

    # Right: a propeller for luck, the seat of the folding key, the battery post.
    s = deck(176, 14, [(0, 74, 1.0, OCHRE), (70, 240, -2.0, OXIDE)], right=True)
    s.weld(s.curve((71, LIP - 3), (73, LIP + 9), (70, LIP + 18)), 2.8, 7)
    s.rebar(s.curve((-8, BAR), (52, BAR), (62, BAR + 3), (66, LIP + 9)), 3.3, 14)
    s.weld([(62, LIP + 11), (71, LIP + 10)], 2.8, 9, 0.8)
    s.slab(s.rect(-20, LIP - 17, 5.8, LIP + 18.2, 0.6), 0, 18, 1.4, IRON)
    s.screw(3, LIP - 12, 1.7, False)
    s.screw(3, LIP + 6, 1.7, False)
    s.brush([[(77, LIP + 0.6), (100, LIP - 0.4), (124, LIP + 1.2)], [(122.6, LIP - 1), (121, LIP + 9), (123, LIP + 17)], [(78, LIP), (79, LIP + 8), (77, LIP + 18)]], 3.4, 0xb39c6e, 0.85, 0.75, 3)
    s.slab(s.rect(81, LIP + 1.6, 119, LIP + 16.4, 2), 13, 10.4, 1.4, SOOT)
    for a in (-13, 167):
        X, Y = s.turned(38, LIP + 7, a)
        t = np.clip(X / 31, 0, 1)
        half = 5.4 * np.sqrt(np.clip(np.sin(np.pi * (0.10 + 0.86 * t)), 0, 1))
        dd = np.maximum(np.abs(Y + 1.6 * np.sin(t * 3)) - half * 0.86, np.maximum(-X, X - 30.5))
        s.lay(s.cover(dd), 14 + (3.4 + (0.75 - 0.45 * t) * Y) * ramp(-dd, -0.4, 1.8), PROP)
    s.slab(s.circle(38, LIP + 7, 5.2), 15, 21, 1.6, W_BLK)
    s.bolt(38, LIP + 7, 2.7, 2.4, CHROME)
    # Both leads turn down and go in behind the card.
    s.wire(s.curve((172.5, LIP + 60), (172, LIP + 26), (166, LIP + 12), (147, LIP + 6)), 3.4, 15, W_RED)
    clamp(s, 137, LIP + 7, 13)
    s.wire(s.curve((150, LIP + 8), (152.5, LIP - 3), (160.5, LIP - 7), (167.5, LIP + 2), (170.5, LIP + 22), (171, LIP + 60)), 2.4, 17, W_BLK)
    kit.save('deck_r', s)


def cards(kit):
    W, H = STYLE['card_size']
    s = Junk(W, H, 31)
    s.rebar(s.curve((8, 74), (12, 40), (30, 12), (52, 8), (150, 11), (166, 22), (168, 34)), 3.4, 4)
    sheet(s, [(8, 58), (13, 52), (22, 54), (33, 40), (36, 30), (48, 21), (170, 17), (312, 21), (312, 260), (8, 260)], 15, OCHRE, 3.2, 1.4, 12)
    s.H += 2.0 * np.exp(-((s.x - 212) / 2.8) ** 2)
    ink = 0x1f1813
    s.rot -= 0.6 * s.cover(s.rect(60, 22, 165, 37, 3) - 2) + 0.6 * s.cover(s.rect(222, 22, 288, 37, 3) - 2)
    # The mark of whoever shipped it, cut where the sheet was cut.
    for x in (66, 78):
        s.paint(s.cover(np.minimum(s.rect(x - 1.3, 27, x + 1.3, 34.6), s.poly([(x - 4.4, 28.4), (x + 4.4, 28.4), (x, 22.6)]))), ink, 0.9)
    s.paint(s.cover(s.rect(60, 35.4, 84, 36.6)), ink, 0.9)
    s.text(F, 'NET  50 KG', 94, 29.6, 10.5, ink, 0.9, 'lm', 0.10)
    s.text(F, 'KEEP DRY', 224, 29.6, 10.5, ink, 0.9, 'lm', 0.10)
    s.waves(296, 520, 10, 15, pitch=12.4, tall=2.2, slope=-0.012)
    s.weld(s.curve((296, 12), (298, 26), (295, 42)), 3.2, 3)
    sheet(s, [(5, 118), (36, 113), (36, 260), (5, 260)], 18, BLUE, 2.4, 1.0, 22, 8)
    s.weld(s.curve((5, 116), (20, 114.5), (36, 113)), 3.0, 5)
    board(s, 12.5, 66, 29.5, 104, 16, 2)
    s.lamp(20, 98.6, 1.5, 0xd8301a)
    for i, m in enumerate((W_RED, W_YEL, W_BLK, W_GRN)):
        s.wire(s.curve((16 + i * 3.4, 69), (15 + i * 2.6, 58 - i * 2), (21 + i * 3, 46), (28 + i * 3, 33 - i), (44 + i * 2, 26 + i * 1.6), (58, 40 + i)), 1.15, 19 + i * 0.5, m)
    d = glass(s, 42, 46, 450, 176, 14, 8.5, 0.18)
    s.cracks(451, 178, 8, 74, 0.6, 3.0, 4.9, d)
    s.cracks(300, 40, 5, 20, 0.5, 0.2, 2.9, d)
    s.tape((421, 28), (466, 60), 15, TAPE, 23)
    s.tape((22, 170), (58, 190), 13, TAPE, 43)
    for x in (326, 388.2):
        s.screw(x - 1, 27, 2.4)
    s.hole(188, 28, 2.4)
    s.tie(24, 136, 3, 21, W_BLK, 7, drilled=True)
    s.tie(24, 154, -4, 21, W_WHT, 7, drilled=True)
    s.rub(110, 19, 40, 5, 0.3)
    s.rub(26, 50, 14, 10, 0.3)
    kit.save('card', s)

    s = Junk(14, H, 32)
    s.waves(-120.4, 11, 10, 15, pitch=12.4, tall=2.2, slope=-0.012)
    s.weld(s.curve((9.5, 14), (10.5, 60), (9, 120), (10, 200)), 2.2, 3)
    kit.save('end', s)


def pods(kit):
    W, H = STYLE['pod_size']
    s = Junk(W, H, 41)
    s.rebar(s.curve((262, 40), (264, 14), (277, 7.8), (404, 9.6), (418, 16), (422, 40)), 3.2, 3)
    sheet(s, [(238, 16), (300, 17), (404, 19), (412, 26), (440, 27), (453, 38), (464, 42), (467, 60), (467.6, 160), (238, 160)], 13, OXIDE, 2.8, 1.2, 31)
    s.waves(1.8, 256, 8.4, 12, pitch=12.25, tall=2.3, slope=0.012)
    s.weld(s.curve((254, 14), (253, 40), (255.5, 80)), 3.0, 11)
    # Little rust here, or the waves do not show.
    s.rot -= 0.34 * (s.x < 30) * (s.y > 13)
    s.screw(8.2, 20, 2.1)
    s.hole(17.4, 40, 1.9)

    # A cracked telephone, taped at one end and tied at the other.
    d = s.box(139, 32.5, 226, 54, 10, 0.8)
    for x0, x1 in ((72, 86), (92, 126)):
        s.slab(s.rect(x0, 3.2 + (x0 - 72) * .014, x1, 9, 1), 8, 16, 1.2, ALU)
    s.slab(d, 13, 24, 3.0, ALU)
    s.slab(d + 2.0, 23.4, 24.2, 1.0, BLACK)
    s.slab(s.rect(36.6, 15.6, 239.4, 49.4, 2), 24.2, 23.4, 1.0, SOOT)
    s.slab(s.rect(38, 17, 238, 48, 1), 23.4, 23.4, 1, GLASS)
    s.slab(s.circle(244.6, 33, 2.0), 24, 23, 1.0, CHROME)
    s.lay(s.cover(s.circle(244.6, 33, 1.2)), 23 + 0 * s.x, HOLE)
    s.cracks(240, 10, 8, 60, 0.7, 1.5, 3.3, d + 2)
    s.tape((31, 2), (30, 66), 11, TAPE, 51)
    s.tie(245, 33, 91, 60, W_WHT, 7, 3.4)
    s.wire(s.curve((252, 28), (262, 25), (264, 40), (258, 53), (250, 63), (232, 69), (208, 66)), 1.9, 17, W_WHT)
    # Its wires come through the sheet to a dead board.
    s.slab(s.circle(11, 66, 4.6), 14, 16.5, 1.4, W_BLK)
    s.slab(s.circle(11, 66, 2.8), 16.5, 12, 0.8, HOLE)
    for i, m in enumerate((W_YEL, W_RED, W_BLK)):
        s.wire(s.curve((11, 65 + i), (34, 63 + i * 4), (68, 70 - i * 2), (104, 64 + i * 3)), 1.3, 17 + i, m)
    board(s, 101, 60.5, 159, 75.5, 14, -1.0, 8)
    s.slab(s.circle(149, 68, 1.5), 16, 17.6, 1.0, IVORY)
    s.rope(s.curve((157, 70), (181, 74), (211, 69.5), (242, 73), (262, 67)), (W_BLU, W_ORG), 1.5, 1.5, 14, 17)

    # A test meter lying on its side.
    d = s.box(361, 46, 208, 56, 9, 0.6)
    s.slab(d, 13, 24, 4.2, YELLOW)
    s.slab(s.box(361, 46, 196, 45, 6, 0.6), 24, 22.6, 1.4, PLASTIC)
    s.slab(s.rect(264.5, 25.5, 417.5, 56.5, 2.5), 22.6, 24, 1.2, BLACK)
    s.slab(s.rect(265.6, 26.6, 416.4, 55.4, 1.5), 24, 20, 1.4, SOOT)
    s.slab(s.rect(267, 28, 415, 54, 1), 20, 20, 1, GLASS)
    for i in range(12):
        a = np.radians(150 + i * 24)
        s.paint(s.cover(s.path([(440 + np.cos(a) * 14.4, 39 + np.sin(a) * 14.4), (440 + np.cos(a) * 16.6, 39 + np.sin(a) * 16.6)])[0] - 0.5), (0xe0d6bc, 0xc84a30, 0xd8a83a)[i % 3], 0.9)
    knob(s, 440, 39, 12, 22.6, cap=PLASTIC, mark=-62)
    for i, m in enumerate((W_BLK, W_RED)):
        x = 432 + i * 15
        s.slab(s.circle(x, 63.4, 3.6), 22.6, 25, 1.4, m)
        s.slab(s.circle(x, 63.4, 1.6), 25, 21, 1.0, HOLE)
    for i in range(4):
        s.slab(s.rect(278 + i * 34, 59, 300 + i * 34, 65, 2.6), 22.6, 24.6, 1.4, (BLUE, IVORY, IVORY, W_ORG)[i])
    s.tape((378, 5), (381, 24), 13, TAPE, 61)
    s.tape((437, 81), (464, 54), 12, GUM, 71)
    s.tape((249, 36), (272, 15), 9, GUM, 83)
    s.rub(336, 19, 60, 3, 0.25)
    s.rub(260, 24, 9, 9, 0.5)
    s.soot += 0.5 * np.exp(-(np.hypot(s.x - 440, s.y - 39) / 21) ** 4) + 0.45 * np.exp(-((s.y - 73) / 6) ** 2) * (s.x > 258) + 0.35 * np.exp(-((s.y - 74) / 5) ** 2) * (s.x < 250)
    kit.save('pod', s)


def mounts(kit):
    for name in ('mount', 'mount_sw', 'rail'):
        s = Junk(112, 62, 51 + len(name))
        s.rope([(108, -12.4), (108, 74.4)], (W_YEL, W_RED, W_BLK), 1.4, 1.5, 20.6667, 4)
        s.wire([(101, -9.81), (101, 71.8)], 3.2, 6, REBAR, ribs=1, every=62 / 19, depth=0.55, slant=0.7)
        if name == 'rail':
            s.tie(104, 31, 6, 15, W_BLK, 5)
            kit.save(name, s)
            continue
        sw = name == 'mount_sw'
        d = s.box(52.5, 31, 100, 59, 2, 0.5 if sw else -0.6) + 0.5 * s.waver(s.x + s.y, 11, 4) + 0.3 * s.waver(s.x - s.y, 5, 7)
        s.slab(d, 5, 15, 2.2, OCHRE if sw else BLUE)
        if sw:
            red = 0x8e2619
            s.brush([[(-2, 5), (40, 3.4), (108, 5.6)], [(4.6, 1), (4, 30), (6, 64)], [(100, 1), (101, 34), (99.6, 64)], [(108, 57.6), (60, 59), (2, 57)]], 9.5, red, 0.95, 0.22, 31)
            for x, n in ((3.4, 24), (101.6, 18)):
                s.brush([[(x, 22), (x, 22 + n)]], 1.6, red, 0.95, 0.2, n)
        s.slab(s.rect(7.4, 5.4, 98.6, 56.6, 3), 15, 17, 1.2, BLACK)
        s.slab(s.rect(9, 7, 97, 55, 1.5), 17, 11, 1.4, SOOT)
        s.slab(s.rect(10, 8, 96, 54, 1), 11, 11, 1, GLASS)
        if sw:
            s.tie(101, 14, 2, 14, W_BLK, 0)
            s.tie(101, 48, -3, 14, W_BLK, 0)
        else:
            s.tape((96.5, 40), (113, 43), 11, TAPE, 71)
            s.tie(101.5, 13, 3, 13, W_WHT, 0)
        kit.save(name, s, wear=0.8)
    s = Junk(112, 12, 52)
    s.rope(s.curve((108, 20), (108, 9), (113, 3)), (W_YEL, W_RED, W_BLK), 1.4, 1.5, 20.67, 4)
    s.rebar([(101, 20), (101, 7), (99, 3.6)], 3.2, 6)
    kit.save('rack', s)


def rims(kit):
    lit = M(0xd79a28, 0.35, 0.6, 0.15, dirt=0.3, rust=0.0, under=0x8a5a1c)
    for name, z0, z1, m in (('rim', 0, 5.0, IRON), ('rim_on', 0, 5.4, lit), ('rim_in', 3, -1.5, IRON)):
        w, h = 164, 134
        s = Junk(w, h, 61)
        d = s.rect(0.6, 0.6, w - .6, h - .6, 1.6) + 0.35 * np.abs(s.waver(s.x + s.y, 9, 2))
        s.slab(d, z0, z1, 2.4 if z1 < 0 else 1.6, m)
        s.slab(s.rect(3.8, 3.8, w - 3.8, h - 3.8, 1), z1, z1 - 3.2, 1.2, SOOT)
        if name != 'rim_in':
            for x, y in ((3, 3), (w - 3, 3), (3, h - 3), (w - 3, h - 3)):
                s.weld([(x - 1.6, y - 1.6 if (x < 9) == (y < 9) else y + 1.6), (x + 1.6, y + 1.6 if (x < 9) == (y < 9) else y - 1.6)], 1.7, int(x + y), 0.3)
        rgb, a = s.render(wear=0.7, dirt=0.6, light=1.12 if z1 > 0 else 0.66)
        hole = 1 - np.clip(s.rect(4.4, 4.4, w - 4.4, h - 4.4, 1.0) * S + 0.5, 0, 1)
        q = np.minimum(np.minimum(s.x - 4.4, w - 4.4 - s.x) * 1.4, np.minimum((s.y - 4.4) * (0.8 if z1 > 0 else 0.4), (h - 4.4 - s.y) * 2))
        dim = 0.62 * np.exp(-np.clip(q, 0, None) / 1.8)
        kit.keep(name, rgb * (1 - hole[..., None]), a * (1 - hole) + dim * hole)


def calm(kit, name, s, **k):
    """The game cuts these in four and joins the quarters: marks stay in the corners, the rest runs even."""
    rgb, a = s.render(**k)
    h, w = a.shape
    ex, ey = np.minimum(s.x, s.w - s.x), np.minimum(s.y, s.h - s.y)
    row = rgb[:, int(w * 0.3):int(w * 0.7)].mean(1)[:, None]
    col = rgb[int(h * 0.35):int(h * 0.65)].mean(0)[None]
    mean = rgb[(ex > s.w * 0.3) & (ey > s.h * 0.35)].mean(0)
    side = ramp(ey - ex, -2, 2)[..., None]
    even = row * (1 - side) + col * side
    reach = 11 if s.h > 40 else 8
    even += (mean - even) * ramp(np.minimum(ex, ey), reach - 4, reach)[..., None]
    far = {'blank': (17, 27)}.get(name.split('_')[0], (9, 14))
    t = ramp(np.hypot(ex, ey * 1.15) + 5 * (s.fbm(5, 2) - 0.5), *far)[..., None]
    if name.endswith('_in'):
        # Pushed in: the frame throws its shade from above and the left, only the lower edge has light.
        deep = 0.47 * (1 - 0.72 * np.exp(-np.clip(s.y - 2.5, 0, None) / 4.0)) * (1 - 0.42 * np.exp(-np.clip(s.x - 2.5, 0, None) / 3.0))
        rgb, even = rgb * deep[..., None], even * deep[..., None]
        foot = np.exp(-((s.h - 2.6 - s.y) / 0.8) ** 2) * (s.x > 3) * (s.x < s.w - 3)
        rgb, even = rgb + 0.10 * foot[..., None], even + 0.10 * foot[..., None]
    fine = (0.045 * (s.fbm(1.6, 2) - 0.5) + 0.03 * (s.fbm(7, 2) - 0.5) + 0.075 * s.scratches(int(s.w * s.h / 300), (5, 22)))[..., None]
    kit.keep(name, rgb + (even + fine - rgb) * t, np.where(t[..., 0] > 0.5, np.minimum(ex, ey) > 1.6, a) if s.h > 40 and 'blank' in name else a)


def pushes(kit):
    cap = M(0x3a332c, 0.0, 0.34, 0.9, dirt=0.8, rust=0.30, under=0x6b5a40, fade=0.1)
    for name, z in (('btn', 8.0), ('btn_in', -3.0)):
        w, h = 116, 72
        s = Junk(w, h, 81)
        s.slab(s.rect(0.4, 0.4, w - .4, h - .4, 2.5), 0, 0.6, 1, HOLE)
        up = s.rect(2, 2, w - 2, h - 2, 3) + 0.4 * np.abs(s.waver(s.x - s.y, 8, 3))
        s.slab(up, 0, z, 4.0, cap)
        calm(kit, name, s, wear=0.7, dirt=0.8)
    for i, (name, m) in enumerate((('blank', M(0x372b23, 0, 0.2, rust=0.56, under=0x5a4a38)), ('blank_b', M(0x34332f, 0, 0.2, rust=0.40, under=0x4a4638, dirt=0.8)))):
        w, h = 116, 72
        s = Junk(w, h, 87 + i)
        s.slab(s.box(w / 2, h / 2, w - 2.4, h - 2.4, 1.5, 0.5 if i else -0.4) + 0.5 * np.abs(s.waver(s.x + s.y, 12, i)), 0, 3.4, 1.6, m)
        for x, y in ((9, 9), (w - 9, h - 9)) if i else ((9, h - 9), (w - 9, 9)):
            s.screw(x, y, 2.0, False)
        calm(kit, name, s, light=0.78, dirt=1.2)
    for name, z in (('key', 6.5), ('key_in', -2.0)):
        w, h = 170, 34
        s = Junk(w, h, 82)
        s.slab(s.rect(0.5, 0.5, w - .5, h - .5, 2), 0, 0.5, 1, HOLE)
        s.slab(s.rect(1.8, 1.8, w - 1.8, h - 1.8, 2.5), 0, z, 3.0, cap)
        calm(kit, name, s, wear=0.6, dirt=0.7)
    w, h = 760, 40
    s = Junk(w, h, 71)
    d = s.rect(1, 1, w - 1, h - 1.6, 2) + 0.8 * np.abs(s.waver(s.x, 21, 2)) + 0.4 * s.waver(s.x, 6, 4)
    s.slab(d, 0, 10, 2.6, OCHRE)
    s.slab(np.maximum(d, 700 - s.x), 0, 11.5, 2.6, BLUE)
    s.slab(np.maximum(d, s.x - 74), 0, 11.5, 2.6, OXIDE)
    s.weld([(74, 0), (74, 40)], 2.6, 2)
    s.weld([(700, 0), (700, 40)], 2.6, 5)
    s.slab(s.rect(6, 6, w - 6, h - 6.6, 2), 10, 5, 2.0, SOOT)
    s.slab(s.rect(8, 8, w - 8, h - 8, 1.5), 5, 5, 1, GLASS)
    kit.save('plate', s)


GROUPS = (map_set, decks, cards, pods, mounts, rims, pushes)


class Yard(Kit):
    def keep(self, name, rgb, a):
        # Levels of cover and colours nobody sees are kept cheap to store.
        rgb = cv2.GaussianBlur(rgb.astype(np.float32), (0, 0), 0.45)
        super().keep(name, rgb, np.round(np.clip(a, 0, 1) * 20) / 20)
        rgb, a = self.parts[name]
        far = ramp(nd.distance_transform_edt(a < 0.02), 3, 9)[..., None]
        self.parts[name] = (rgb + (cv2.GaussianBlur(rgb, (0, 0), 16) - rgb) * far).astype(np.float32), a


def console(out):
    return Yard('ashfall', out, **STYLE)


def build(out):
    kit = console(out)
    for g in GROUPS:
        g(kit)
    kit.pack()


if __name__ == '__main__':
    build(sys.argv[1])
