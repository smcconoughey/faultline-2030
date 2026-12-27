# The Chinese console: python3 china.py <folder>. Anodised, faceted, flush; one
# red line climbs over every part of it. FL_HAN names the lettering face
# (Noto Sans SC, OFL, cut down to the characters used here).
import os
import sys

import numpy as np
from scipy import ndimage as nd

HERE = os.path.dirname(os.path.abspath(__file__))
from kit import DECK, Kit
from steel import *

F = os.environ.get('FL_HAN', os.path.join(HERE, 'fonts/NotoSansSC.ttf'))
R2 = 2 ** 0.5
LIP = 10
MAP_W, MAP_H, CARD_W, CARD_H, POD_W, POD_H = 266, 284, 466, 176, 672, 67
SINK = 25                       # how far the pod reaches down over the deck
FACET, LINE = 5.5, 7.8          # width of the cut edge; the red line's way in from the rim
KNEE = LINE * R2                # the same measured across a corner cut at 45 degrees

ALU = Mat(0x6f7c87, 0.32, 0.42, 1.0, dirt=0.46)
PALE = Mat(0x788590, 0.34, 0.44, 1.0, dirt=0.44)
GRAPH = Mat(0x2c343b, 0.24, 0.42, 0.5, dirt=0.46)
KEY = Mat(0x353d44, 0.18, 0.40, 0.8, dirt=0.40)
DULL = Mat(0x262c31, 0.18, 0.36, 0.55, dirt=0.46)
RED = Mat(0x93121a, 0.10, 0.86, 0.0, dirt=0.25)
GOLD = Mat(0xd0953a, 0.55, 0.62, 0.0, dirt=0.2)
SCREW = Mat(0x98a2a9, 0.75, 0.6, 0.0, dirt=0.4)
SEAM = Mat(0x0a0d10, 0.0, 0.2, 0.0, dirt=0.3)
GLASS = Mat(0x080d12, 0.0, 0.3, 0.0, dirt=0.2)
WIRE = Mat(0x7c848a, 0.0, 0.34, 0.0, dirt=0.5)
PAPER = Mat(0xb9b3a0, 0.0, 0.12, 0.0, dirt=0.5)
WHITE, INK, STAMP = 0xd6dee2, 0x15191d, 0xa3242a
FRAME = Mat(0x3b464e, 0.28, 0.42, 1.0, dirt=0.4)
LIT = Mat(0xffbe52, 0.45, 0.7, 0.0, dirt=0.0)


class Desk(Sheet):
    def facet(self, d, z0, z1, w, m):
        """A plate whose edge is cut flat, not rounded."""
        self.lay(self.cover(d), z0 + (z1 - z0) * np.clip(-d / w, 0, 1), m)

    def box(self, x0, y0, x1, y1, c, r=0.0):
        """A rectangle with its corners cut: c for all, or upper left, upper right, lower right, lower left."""
        a, b, e, f = c if isinstance(c, tuple) else (c,) * 4
        p = [(x0, y0 + a), (x0 + a, y0), (x1 - b, y0), (x1, y0 + b), (x1, y1 - e), (x1 - e, y1), (x0 + f, y1), (x0, y1 - f)]
        return self.poly([q for i, q in enumerate(p) if q != p[i - 1]], r)

    def seam(self, d, w=0.45, deep=1.3):
        """A hairline gap along d = 0, its lower lip catching light."""
        self.H -= deep * np.exp(-(d / w) ** 2)
        self.col += (SEAM.col - self.col) * (0.85 * np.exp(-(d / w) ** 2))[..., None]

    def lacquer(self, pts, w=1.45):
        d, _ = self.path(pts)
        inside = self.A > 0.5
        self.seam(np.abs(d) - w - 0.35, 0.4, 0.9)
        c = self.cover(d - w) * inside
        base = self.H + 0.3 + 0.75 * np.sqrt(np.clip(1 - (d / (w + 0.3)) ** 2, 0, 1))
        self.lay(c, base, RED, solid=False)

    def screw(self, x, y, r=2.5, turn=0.0, seal=None):
        """A hexagon screw, flush in its sink."""
        x0, x1, y0, y1 = (int(max(0, (v + k * r * 2) * S)) for v, k in ((x, -1), (x, 1), (y, -1), (y, 1)))
        w = np.s_[y0:y1, x0:x1]
        base = float(np.median(self.H[w]))
        d = np.hypot(self.x[w] - x, self.y[w] - y)
        a = np.arctan2(self.y[w] - y, self.x[w] - x) + turn
        self.part(w, d - r - 0.5, base, base - 0.9, 0.7, SEAM)
        self.part(w, d - r + 0.05, base - 0.8, base + 0.25, 0.8, SCREW)
        k = np.pi / 3
        self.part(w, d * np.cos((a % k) - k / 2) - r * 0.5, 0, 0, 1, HOLE, base - 1.2 + 0 * d)
        if seal:
            t = seal
            p = self.path([(x + np.cos(t) * r * 0.55, y + np.sin(t) * r * 0.55), (x + np.cos(t) * r * 2, y + np.sin(t) * r * 2)])[0]
            self.paint(self.cover(p - 0.4), 0xc8a13a, 0.8)

    def ribs(self, d, along, pitch, z0, z1, m, wide=0.5, dust=0.5):
        """Machined fins: d bounds the field, `along` runs across the fins."""
        q = np.abs((along / pitch) % 1 - 0.5) * pitch
        h = np.clip((pitch * wide / 2 - q) * 1.5 + 0.5, 0, 1)
        c = self.cover(d)
        self.lay(c, z0 + (z1 - z0) * h, m)
        self.chips *= 1 - 0.7 * c
        lie = c * (1 - h) * dust * (0.35 + 0.65 * ramp(self.fbm(14, 3), 0.4, 0.66))
        self.col += (hexc(0x857b69) - self.col) * lie[..., None]

    def thumb(self, x, y, r, turn=0.4, a=1.0):
        """A finger left here: ridges of grease that dull the metal."""
        u, v = self.x - x, self.y - y
        p, q = u * np.cos(turn) + v * np.sin(turn), (-u * np.sin(turn) + v * np.cos(turn)) / 1.35
        rho = np.hypot(p, q + 0.25 * np.abs(p))
        env = ramp(1 - np.hypot(p, q) / r, 0.0, 0.45) * ramp(self.fbm(7, 3), 0.28, 0.5) * a
        ridge = 0.5 + 0.5 * np.sin((rho + 2.4 * self.fbm(6, 2) + 0.12 * p) * 2 * np.pi / 1.5)
        self.col += (hexc(0x39424a) - self.col) * (env * (0.05 + 0.22 * ridge))[..., None]
        self.gloss *= 1 - 0.5 * env * ridge

    def write(self, s, x, y, size, col=WHITE, a=0.8, anchor='mm', spacing=0.08):
        self.text(F, s, x, y, size, col, a, anchor, spacing)

    def column(self, s, x, y, size, col=WHITE, a=0.8, step=1.18):
        """Characters set one below the other."""
        for i, c in enumerate(s):
            self.write(c, x, y + i * size * step, size, col, a)

    def tab(self, pts, z):
        """A graphite plate let in flush."""
        d = self.poly(pts)
        self.seam(d - 0.5, 0.45, 1.4)
        self.facet(d, z - 0.7, z + 0.1, 0.8, GRAPH)

    def smear(self, x, y, rx, ry, turn=0.0, a=0.4, col=0x23211d, bend=0.002):
        """A sleeve or a rag went over it: streaks along one way, slightly bent."""
        u, v = self.x - x, self.y - y
        p, q = u * np.cos(turn) + v * np.sin(turn), -u * np.sin(turn) + v * np.cos(turn)
        q = q + bend * p * p
        line = nd.gaussian_filter1d(self.rng.standard_normal(4096), 1.6)
        line = 0.5 + 0.28 * line / line.std()
        w = np.exp(-(p / rx) ** 4 - (q / ry) ** 2) * ramp(self.fbm(9, 3), 0.25, 0.6)
        w = w * np.clip(line[np.clip((q + 200) * 5, 0, 4095).astype(int)], 0, 1) * a * (self.metal > 0.1)
        self.col += (hexc(col) - self.col) * w[..., None]
        self.gloss *= 1 - 0.4 * w

    def chip(self, x, y, r):
        """Lacquer knocked off, its primer in sight."""
        red = (self.col[..., 0] > 2.2 * self.col[..., 1]) & (self.col[..., 0] > 0.3)
        c = ramp(r - np.hypot((self.x - x) * 0.6, self.y - y) + 3 * (self.fbm(2.2, 3) - 0.5), -0.2, 0.3) * red
        self.H -= 0.5 * c
        self.col += (hexc(0x6d6a66) - self.col) * c[..., None]
        self.gloss *= 1 - 0.6 * c

    def scuff(self, x, y, rx, ry, n=30, a=1.0):
        """Fine scratches from sleeves, rings and tools, only where they reach."""
        w = np.exp(-((self.x - x) / rx) ** 2 - ((self.y - y) / ry) ** 2)
        sc = self.scratches(int(n * self.w * self.h / (rx * ry * 4)), (4, 16)) * ramp(w, 0.25, 0.8) * self.chips
        self.col += (hexc(0xa9b2b7) - self.col) * (0.75 * a * sc)[..., None]

    def is_red(self):
        return (self.col[..., 0] > 2.2 * self.col[..., 1]) & (self.col[..., 0] > 0.3)

    def chafe(self, w, rough=8.0, a=1.0):
        """Paint worn through where `w` (0 to 1) says it is handled: ragged, primer showing, then bright alloy."""
        n = 0.80 * self.fbm(rough, 4) + 0.20 * self.fbm(1.8, 2)
        k = w + 1.35 * (n - 0.5)
        on = ramp(w, 0.10, 0.26) * (self.metal > 0.16) * (self.A > 0.5) * (1 - 0.8 * self.is_red()) * a
        c, core = ramp(k, 0.55, 0.61) * on, ramp(k, 0.67, 0.80) * on
        self.H -= 0.35 * c
        self.col += (hexc(0x34383a) - self.col) * (0.92 * c)[..., None]
        self.col += (hexc(0x80878a) * (0.75 + 0.5 * n[..., None]) - self.col) * core[..., None]
        self.metal += (0.62 - self.metal) * core
        self.gloss += (0.6 - self.gloss) * core

    def edge(self, d, w, x=None, y=None):
        """For chafe(): close to the outline d = 0, strongest where x or y (centre, reach) says."""
        e = np.exp(-(np.clip(np.abs(d), 0, None) / w) ** 2)
        for v, q in ((self.x, x), (self.y, y)):
            if q:
                e = e * np.exp(-(np.abs(v - q[0]) / q[1]) ** 4)
        return e

    def soot(self, d, reach, foot, fall=30, a=0.8, col=0x14120f):
        """What a vent breathes out: thick at its lips, thin beside it, dripping down below `foot`."""
        n = nd.gaussian_filter(self.rng.standard_normal(self.shape), (9 * S, 0.8 * S))
        n = np.clip(1.0 + 0.3 * n / n.std(), 0, 1.5)
        lie = np.exp(-(np.clip(d, 0, None) / reach) ** 1.5) * (0.85 + 0.9 * (self.fbm(9, 4) - 0.25))
        under = np.exp(-np.clip(self.y - foot, 0, None) / fall) * n * (self.y > foot)
        dx = np.clip(np.hypot(d, 0) - np.clip(self.y - foot, 0, None), 0, None)
        c = np.clip(np.maximum(lie, under * np.exp(-(dx / reach) ** 2)), 0, 1) * a * (d > -0.4)
        self.col += (hexc(col) - self.col) * c[..., None]
        self.gloss *= 1 - 0.7 * c
        self.metal *= 1 - 0.6 * c

    def grease(self, pts, w, a=0.85, col=0x120f0b, drip=0.0):
        """Black grease that has crept along a line of points, wet in the middle."""
        d, along = self.path(pts)
        q = d / (w * (0.55 + 0.9 * self.fbm(8, 3)) * np.exp(-along * drip))
        c = np.clip(1.35 - q, 0, 1) ** 0.7 * a * (self.A > 0.5) * (self.H > 6)
        self.col += (hexc(col) - self.col) * c[..., None]
        self.gloss += (0.85 - self.gloss) * ramp(1 - q, 0.1, 0.6) * (self.H > 6)
        self.metal *= 1 - 0.7 * c
        halo = np.exp(-(np.clip(q - 0.8, 0, None) / 1.1) ** 2) * (self.H > 6)
        self.col += (hexc(0x3b352c) - self.col) * (0.40 * halo * a)[..., None]

    def run(self, x, y, length, w=1.6, a=0.5):
        """Dirty water that ran down from a gap and dried: dark, with a pale edge."""
        u = (self.x - x - 0.5 * np.sin(self.y / 5 + x)) / (w * (0.7 + 0.5 * np.exp(-(self.y - y) / length)))
        v = ramp(self.y, y, y + 1.5) * np.exp(-np.clip(self.y - y, 0, None) / length * 1.6) * a
        self.col *= 1 - (0.42 * v * np.exp(-u ** 4))[..., None]
        self.col += (hexc(0x9a9484) - self.col) * (0.35 * v * np.exp(-((np.abs(u) - 1.15) / 0.3) ** 2))[..., None]

    def silt(self, d, a=0.5, col=0x82796a):
        """Loess dust lying where a cloth does not get to."""
        c = np.clip(np.exp(-np.abs(d) / 2.2), 0, 1) * ramp(self.fbm(10, 4), 0.36, 0.68) * a
        self.col += (hexc(col) - self.col) * c[..., None]

    def finish(self, sheen=0.08, light=0.97, dirt=1.7, glow=None, dust=1.0, polish=0.16, deck=None, joint=None):
        """`deck`: where its top is, for lengths that must meet; `joint`: where along x they do."""
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        g = lambda a, s: nd.gaussian_filter(a, s, mode=md)
        n = lambda: self.rng.standard_normal(self.shape).astype(np.float32)
        streak = g(n(), (0.5, 7)) * 3 + 0.5 * n()
        streak = streak / (streak.std() + 1e-6) * np.clip(self.metal * 3, 0, 1)
        even = ramp(np.minimum(self.x, self.w - self.x), 2, 60) if self.wrap else 1.0 if joint is None else ramp(np.abs(self.x - joint), 2, 60)
        self.col *= (1 + 0.016 * streak + (0.12 if self.wrap else 0.32) * even * (self.fbm(46, 3) - 0.5))[..., None]
        self.H += 0.005 * streak
        # Edges are polished a little everywhere; where hands go the anodising
        # is through, down to the bright alloy.
        H = np.where(self.A > 0.02, self.H, 0)
        rim = np.clip(H - g(H, 1.1 * S), 0, None) / 0.9
        fine = self.fbm(3, 4)
        hand = np.clip(self.worn, 0, 1)
        self.col += (hexc(0xa9b4bb) - self.col) * (np.clip(rim, 0, 1) * polish * self.chips)[..., None]
        k = rim * hand * (0.3 + 1.7 * fine) * 2 + hand * (fine - 0.18)
        bare = ramp(k, 0.42, 0.60) * self.chips * 0.85
        self.col += (hexc(0xaeb6ba) - self.col) * bare[..., None]
        self.metal += (0.72 - self.metal) * bare
        self.gloss += (0.6 - self.gloss) * bare
        self.chips[:] = 0
        self.worn[:] = 0
        up = np.clip(-np.gradient(g(H, 0.5 * S), 1 / S)[0] * -1, 0, 1) * (self.metal > 0.12)
        lie = g(n(), (5 * S, 26 * S)) + 0.6 * g(n(), (1.5 * S, 7 * S)) * 0.3
        lie = ramp(0.5 + 0.22 * lie / (lie.std() + 1e-6), 0.2, 0.9)
        film = up * lie * (1 - bare) * 0.34 * dust
        self.col += (hexc(0x8a8271) - self.col) * film[..., None]
        # What a cloth misses gathers at the foot of every step.
        low = np.clip(g(H, 2.4 * S) - H, 0, 1.6) / 1.6 * (self.metal > 0.12) * (0.35 + 0.65 * lie)
        self.col += (hexc(0x2a2620) - self.col) * (0.55 * low * dust)[..., None]
        a = self.ink[..., 3] * (0.7 + 0.3 * ramp(fine, 0.32, 0.5))
        self.col += (self.ink[..., :3] - self.col) * a[..., None]
        self.ink[:] = 0
        v = np.zeros(self.shape, np.float32)
        if sheen:
            v = np.sin(((self.y - deck) * 0.9 if deck is not None else self.x * 0.55 + self.y * 0.9) / 34 + 0.9)
        rgb, a = self.render(wear=0, dirt=dirt, scratch=0.5, light=(light * (1 + sheen * v))[..., None])
        if glow is not None:
            rgb = np.clip(rgb + glow, 0, 1)
        return rgb, a

    def drop(self, rgb, a, body, reach=5.0, dark=0.5):
        """The shadow a part standing proud throws on its neighbour."""
        d = self.poly(body) if isinstance(body, list) else body
        sh = dark * np.exp(-(np.clip(d + 0.6, 0, None) / (reach * 0.45)) ** 2)
        sh = np.where(d > reach, 0, sh)
        edge = np.clip(1 + d / 0.6, 0, 1) * (a > 0.02)
        rgb = rgb * (1 - 0.75 * edge[..., None])
        return rgb * a[..., None] / np.maximum(a + sh * (1 - a), 1e-4)[..., None], a + sh * (1 - a)


def pane(s, x0, y0, x1, y1, z, cut=(3, 3, 3, 3), wide=4.0, m=GRAPH, deep=6.0):
    """A glass set flush: hairline, thin graphite liner, straight wall down."""
    a = tuple(c + wide * 0.6 if c else 0 for c in cut)
    s.seam(s.box(x0 - wide - 0.4, y0 - wide - 0.4, x1 + wide + 0.4, y1 + wide + 0.4, a), 0.5, 1.6)
    s.facet(s.box(x0 - wide, y0 - wide, x1 + wide, y1 + wide, a), z - 0.6, z, 0.8, m)
    s.facet(s.box(x0 - 1.6, y0 - 1.6, x1 + 1.6, y1 + 1.6, cut), z, z - deep, 1.8, DULL)
    c = s.cover(s.box(x0 - 0.2, y0 - 0.2, x1 + 0.2, y1 + 0.2, cut))
    s.lay(c, z - deep, GLASS)
    s.col += (hexc(0x24384a) - s.col) * (0.42 * c * np.exp(-np.clip(s.y - y0, 0, None) / (0.22 * (y1 - y0) + 2)))[..., None]
    s.chips *= 1 - c
    q = np.minimum(np.hypot(s.x - x0, s.y - y1), np.hypot(s.x - x1, s.y - y1))
    s.col += (hexc(0x55524a) - s.col) * (0.5 * c * np.exp(-q / 5.0) * ramp(s.fbm(5, 3), 0.25, 0.6))[..., None]


PARTS = {}


def part(f):
    PARTS[f.__name__.rstrip('_')] = f
    return f


@part
def map_(kit):
    s = Desk(MAP_W, MAP_H, 21)
    R, top = MAP_W - 4, 4
    body = [(-40, top), (R - 46, top), (R, top + 46), (R, MAP_H + 40), (-40, MAP_H + 40)]
    s.facet(s.poly(body), 0, 15, FACET, PALE)
    x, y = R - LINE, top + LINE
    s.lacquer([(-9, y), (R - 46 - KNEE + LINE, y), (x, top + 46 + KNEE - LINE), (x, x - 192 + KNEE), (R + 9, R + 9 - 192 + KNEE)])
    bay = s.box(5.6, 15.4, 216.4, 47, (0, 9, 0, 0))
    s.seam(bay - 0.6, 0.5, 1.6)
    s.facet(bay, 15, 10.5, 2.0, DULL)
    s.silt(np.where(bay < 0, bay + 3, 9), 0.5)
    pane(s, 13, 62, 229, 278, 15, (0, 0, 0, 0))
    for i, px in enumerate(range(20, 230, 36)):
        s.screw(px, 52.4, 2.1, i * 0.5)
    s.screw(243, 65, 2.4, 0.2, seal=2.4)
    s.tab([(240, 75), (251, 75), (254.5, 78.5), (254.5, 260), (251.5, 263), (240, 263), (237, 260), (237, 78)], 15)
    s.column('地图', 246, 85.5, 11.5, WHITE, 0.88)
    s.ribs(s.box(239.4, 110, 252.4, 260, 2), s.y, 4.4, 9, 15, GRAPH)
    s.screw(246, 272, 2.4, 0.9)
    vent = s.box(239.4, 110, 252.4, 260, 2)
    s.soot(vent, 7.5, 261, 46, 0.92)
    s.chafe(np.maximum(0.70 * s.edge(bay, 6, x=(184, 50)), 0.56 * s.edge(bay, 3.6, x=(70, 70))) * (bay > 0))
    s.chafe(0.62 * s.edge(s.poly(body), 5, x=(R - 24, 34)))
    s.chafe(0.52 * s.edge(s.poly(body), 4, x=(96, 40)))
    s.rub(R - 20, 26, 26, 17, 0.55)
    s.rub(60, 5, 60, 3, 0.35)
    s.scuff(R - 26, 26, 22, 14, 36)
    s.smear(R - 28, 27, 26, 9, 0.75, 0.75)
    s.smear(120, 53, 70, 5, 0.02, 0.5)
    s.run(243.4, 264, 20, 3.0, 0.8)
    for x, l in ((8, 26), (20, 10), (92, 8), (164, 9), (222, 24), (231, 40)):
        s.run(x, 49 if x < 230 else 60, l, 2.1, 0.6)
    s.smear(4, 180, 5, 60, 0.0, 0.5)
    s.chip(128, y, 1.7)
    s.thumb(226, 39, 7.5, 0.7)
    s.thumb(236, 55, 7, 0.9, 0.7)
    rgb, a = s.finish()
    kit.keep('map', *s.drop(rgb, a, body))


@part
def lead(kit):
    """The brace from the map down to the deck and the deck's first length are one piece, cut in two."""
    s = Desk(176, 68 + DECK, 13)
    s.facet(s.poly([(-60, -50), (58, 68), (260, 68), (260, 400), (-60, 400)]), 0, 11, FACET, ALU)
    pane(s, 16, 96, 260, 223, 11, (9, 0, 0, 0), 4.2, GRAPH, 8)
    s.lacquer([(-20, -10 + KNEE), (58 - KNEE + LINE, 68 + LINE), (260, 68 + LINE)])
    ribbon(s, 10, 38, 18, 86, 10)
    clamp(s, 5, 33, 71)
    s.facet(s.box(7, 81, 31, 89, (2, 2, 0, 0)), 11, 16, 1.4, GRAPH)
    s.silt(np.maximum(np.abs(s.y - 80) - 1, np.abs(s.x - 19) - 12), 0.5)
    s.tab([(63, 79.6), (104, 79.6), (115.4, 91), (74.4, 91)], 11)
    s.write('命令', 89.2, 85.4, 10.5, WHITE, 0.88, spacing=0.12)
    s.screw(146, 84.6, 2.2, 1.0)
    s.screw(48, 84, 2.2, 0.8, seal=0.7)
    s.smear(130, 84, 26, 6, 0.05, 0.55)
    s.rub(62, 70, 16, 5, 0.5)
    s.chafe(0.60 * s.edge(s.y - 68, 4.5, x=(82, 34)))
    s.grease([(8, 76.5), (30, 76)], 3.2, 0.8)
    s.grease([(8.4, 90), (30, 90.4)], 2.8, 0.9)
    s.grease([(9.2, 88), (8.6, 120), (9.0, 160), (8.2, 214)], 4.6, 0.95, drip=0.007)
    s.grease([(34, 74), (35, 80), (34.6, 93)], 3.4, 0.95)
    s.grease([(27, 90), (27.4, 99)], 2.6, 0.9)
    s.smear(47, 87, 15, 4.5, 0.12, 1.0, 0x14110d)
    s.thumb(128, 85, 7.5, 0.3)
    s.run(48.4, 86.4, 9, 1.7, 0.8)
    s.run(146.4, 86.8, 6, 1.6, 0.6)
    s.run(22, 92, 12, 2.6, 0.7)
    rgb, a = s.finish(deck=68, joint=176)
    # What of the brace is seen only when the deck is folded away.
    f = Desk(176, 68 + DECK, 13)
    f.facet(f.poly([(-60, -50), (58, 68), (58, 400), (-60, 400)]), 0, 11, FACET, ALU)
    f.lacquer([(-20, -10 + KNEE), (58 - LINE, 68 + KNEE - LINE), (58 - LINE, 300)])
    ribbon(f, 10, 38, 18, 300, 10)
    for y in (71, 121, 171):
        clamp(f, 5, 33, y)
        f.screw(41, y + 25, 2.2, y)
        f.run(41.4, y + 27.4, 14, 1.8, 0.7)
        f.grease([(9, y + 4.5), (30, y + 4.8)], 2.2, 0.8)
    low, cover = f.finish(deck=68)
    k = ramp(s.y, 60, 66)
    low, cover = rgb * (1 - k[..., None]) + low * k[..., None], a * (1 - k) + cover * k
    # The map stands over it and keeps the light off.
    dim = (1 - 0.5 * np.exp(-(np.clip(s.x - 4, 0, None) / 3) ** 2))[..., None]
    kit.keep('lead', (low * dim)[:200 * S, 2 * S:58 * S], cover[:200 * S, 2 * S:58 * S])
    kit.keep('deck_l', (rgb * dim)[(68 - LIP) * S:], a[(68 - LIP) * S:])


def ribbon(s, x, y, w, foot, n=9):
    """A flat cable: in from the left, folded once at 45 degrees, down to `foot`; its last wire is red."""
    flat = s.box(-20, y, x + w, y + w, 0)
    flat = np.maximum(flat, ((s.x - x) - (s.y - y)) / R2)
    down = np.maximum(s.box(x, y, x + w, foot, 0), ((s.x - x) - (s.y - y)) / R2)
    base = 11.0
    for d, u, z in ((flat, (s.y - y) / w, 1.4), (down, (s.x - x) / w, 2.8)):
        c = s.cover(d)
        s.col *= 1 - (0.4 * np.exp(-(np.clip(d, 0, None) / 1.6) ** 2) * (1 - c))[..., None]
        s.lay(c, base + z + 0.55 * np.abs(np.sin(np.pi * n * np.clip(u, 0, 1))), WIRE)
        s.col *= 1 - (0.30 * c * np.exp(-((u * n + 0.5) % 1 - 0.5) ** 2 / 0.02))[..., None]
        s.col += (RED.col - s.col) * (0.85 * c * (u > 1 - 1.02 / n))[..., None]


def clamp(s, x0, x1, y):
    """A bar across a cable, with a screw at each end."""
    s.facet(s.box(x0, y - 3, x1, y + 3, 1.5), 11, 15.6, 1.2, GRAPH)
    for x in (x0 + 2.6, x1 - 2.6):
        s.screw(x, y, 1.4)


def deck_base(w, seed, wrap=False, right=False):
    s = Desk(w, DECK + LIP, seed, wrap)
    s.facet(LIP - s.y, 0, 11, FACET, ALU)
    pane(s, -60, LIP + 28, w - 16 if right else w + 60, LIP + 155, 11, (0, 9 if right else 0, 0, 0), 4.2, GRAPH, 8)
    return s


def bank(s, x0, x1):
    """Cooling fins standing behind the deck, their tops in sight over its edge."""
    d = np.maximum(s.box(x0, LIP - 6, x1, LIP + 9, (5, 5, 0, 0)), s.y - LIP)
    s.ribs(d, s.x, 5, 1.5, 6.5, GRAPH, 0.52, 0.35)


@part
def deck(kit):
    s = deck_base(480, 11, wrap=True)
    bank(s, 40, 150)
    bank(s, 330, 440)
    s.lacquer([(-20, LIP + LINE), (500, LIP + LINE)])
    for i, x in enumerate(range(30, 480, 60)):
        s.screw(x, LIP + 16.6, 2.2, i * 0.7)
    for x in (100, 340):
        s.seam(np.maximum(s.path([(x, LIP), (x, LIP + 12), (x + 6, LIP + 18), (x + 6, LIP + 24)])[0], s.y - LIP - 23.4), 0.45, 1.4)
    for i, x in enumerate((30, 210, 330, 450)):
        s.run(x + 0.6, LIP + 18.6, 5 + i, 1.5, 0.8)
    mid = ramp(np.minimum(s.x, 480 - s.x), 3, 22)
    s.chafe(0.47 * s.edge(s.y - LIP, 4) * mid)
    s.chafe(0.37 * s.edge(s.y - LIP - 23.2, 3) * mid)
    kit.keep('deck', *s.finish(deck=LIP))


@part
def deck_r(kit):
    s = deck_base(176, 14, right=True)
    s.lacquer([(-20, LIP + LINE), (200, LIP + LINE)])
    seat = s.box(81, LIP + 1.4, 119, LIP + 16.6, 3)
    s.seam(seat - 0.6, 0.4, 1.2)
    s.facet(seat, 11, 8, 1.4, DULL)
    s.tab([(133.4, LIP + 11.6), (163.4, LIP + 11.6), (152, LIP + 23), (122, LIP + 23)], 11)
    s.write('折叠', 142.7, LIP + 17.4, 10, WHITE, 0.92, spacing=0.06)
    s.chafe(np.maximum(0.72 * s.edge(seat, 4.6), 0.5 * s.edge(s.y - LIP, 5, x=(100, 34))) * (seat > 0.6))
    s.smear(100, LIP + 15, 30, 6, 0.0, 0.7)
    s.chip(126, LIP + LINE, 1.9)
    s.screw(30, LIP + 16.6, 2.2, 0.3)
    s.rub(100, LIP + 8, 30, 9, 0.55)
    s.scuff(100, LIP + 10, 30, 9, 12)
    s.thumb(72, LIP + 14, 7, 0.2)
    s.run(30.4, LIP + 18.6, 6, 1.6, 0.6)
    kit.keep('deck_r', *s.finish(deck=LIP, joint=0))


def sticker(s, x, y, w, h, turn):
    """The inspector's paper label: one line, one stamp, a corner lifting."""
    u, v = (s.x - x) * np.cos(turn) + (s.y - y) * np.sin(turn), -(s.x - x) * np.sin(turn) + (s.y - y) * np.cos(turn)
    d = np.maximum(np.abs(u) - w / 2, np.abs(v) - h / 2)
    lift = ramp(u - v, (w + h) / 2 - 7, (w + h) / 2) * 1.6
    s.col *= 1 - (0.35 * np.exp(-(np.clip(d, 0, None) / 1.4) ** 2) * (d > 0))[..., None]
    z = float(np.median(s.H[np.abs(d) < 1]))
    s.lay(s.cover(d), z + 0.5 + lift, PAPER)
    s.paint(s.cover(np.abs(d + 1.4) - 0.22), 0x54606a, 0.7)
    s.write('检验合格', x - w * 0.16, y + 0.2 - w * 0.16 * turn, 7.6, 0x2a3037, 0.9, spacing=0.0)
    cx, cy = x + w * 0.31, y + 0.4 + w * 0.31 * turn
    r = s.circle(cx, cy, 5.2)
    s.paint(s.cover(np.abs(r) - 0.6) * ramp(s.fbm(4, 3), 0.22, 0.42), STAMP, 0.9)
    s.write('检', cx, cy, 6.8, STAMP, 0.9)


@part
def card(kit):
    s = Desk(CARD_W, CARD_H, 31)
    body = [(12, 18), (24, 6), (CARD_W + 40, 6), (CARD_W + 40, CARD_H + 40), (12, CARD_H + 40)]
    s.facet(s.poly(body), 0, 15, FACET, PALE)
    y0, y1 = CARD_H - DECK + LINE, 6 + LINE
    s.lacquer([(0, y0), (30 + KNEE - y0, y0), (30 + KNEE - y1, y1), (CARD_W + 20, y1)])
    pane(s, 37, 37, 452, 168, 15, (4, 0, 0, 0))
    s.tab([(76.4, 18), (117.4, 18), (104.4, 31), (63.4, 31)], 15)
    s.write('单位', 90.4, 24.7, 10.5, WHITE, 0.88, spacing=0.12)
    for i in range(5):
        s.screw(136 + i * 45, 24.4, 2.2, i * 0.6, seal=2.6 if i == 3 else None)
    s.seam(np.maximum(s.path([(350, 6), (350, 19), (356, 25), (356, 33)])[0], s.y - 32.4), 0.45, 1.4)
    s.screw(CARD_W - 9, 24.4, 2.2, 0.3)
    sticker(s, 398, 24.7, 50, 14, -0.02)
    fins = s.box(19, 62, 31, 152, 3)
    s.seam(fins - 0.6, 0.45, 1.4)
    s.ribs(fins, s.y, 4.5, 9.5, 15, GRAPH)
    s.screw(24.6, 163, 2.2, 0.5)
    s.soot(fins, 7.5, 153, 46, 0.92)
    s.chafe(0.62 * s.edge(s.poly(body), 6, x=(32, 24)))
    s.chafe(0.55 * s.edge(s.poly(body), 4, x=(CARD_W - 150, 50)))
    s.rub(34, 20, 20, 14, 0.5)
    s.scuff(40, 22, 24, 12, 36)
    s.rub(CARD_W - 150, 6, 60, 3, 0.35)
    s.smear(46, 24, 22, 8, -0.75, 0.7)
    s.smear(230, 27, 70, 5, 0.0, 0.5)
    s.thumb(126, 25, 7, 0.4, 0.9)
    s.chip(52, y1, 1.8)
    s.run(24.6, 153.5, 16, 3.2, 0.8)
    for x, l in ((58, 9), (166, 8), (226, 11), (353, 7), (440, 10)):
        s.run(x, 17, l, 2.0, 0.55)
    s.silt(np.where(s.x < 440, np.abs(s.y - 32.0) - 0.2, 9), 0.4)
    rgb, a = s.finish()
    kit.keep('card', *s.drop(rgb, a, body))


@part
def end(kit):
    s = Desk(14, CARD_H, 32)
    s.facet(s.poly([(-40, 6), (2, 6), (12, 16), (12, CARD_H + 40), (-40, CARD_H + 40)]), 0, 15, FACET, ALU)
    s.lacquer([(-9, 6 + LINE), (2 - KNEE + LINE, 6 + LINE), (12 - LINE, 16 + KNEE - LINE), (12 - LINE, 220)])
    kit.keep('end', *s.finish(sheen=0))


@part
def pod(kit):
    s = Desk(POD_W, POD_H, 41)
    W, dk = POD_W, POD_H - SINK
    body = [(3, 44), (43, 4), (W - 43, 4), (W - 3, 44), (W - 3, 58.5), (W - 6.5, 62), (6.5, 62), (3, 58.5)]
    s.facet(s.poly(body), 4, 20, FACET, PALE)
    y0, y1 = dk + LINE, 4 + LINE
    l = [(-9, y0), (47 + KNEE - y0, y0), (47 + KNEE - y1, y1)]
    # The right end came off another box: a warmer grey, its line put on by brush.
    new, cut = ramp(s.x, W - 226.5, W - 226.2), W - 226.5
    s.col += (hexc(0x4c4e43) - s.col) * new[..., None]
    s.metal *= 1 - 0.5 * new
    s.seam(s.x - cut, 0.55, 1.6)
    s.lacquer(l + [(W - x, y) for x, y in l[::-1]])
    s.col += (s.col * hexc(0xb8a8a0) + hexc(0x100804) - s.col) * (new * s.is_red())[..., None]
    s.col += (hexc(0x33383a) - s.col) * (s.is_red() * np.exp(-((s.x - cut) / 1.1) ** 4))[..., None]
    pane(s, 55, 18.5, W - 55, 49, 20, (4, 4, 0, 0), 3.0, GRAPH, 7)
    for x in (226.5, W - 226.5):
        s.facet(np.abs(s.x - x) - 2.2 + 1e3 * (s.y < 17) + 1e3 * (s.y > 50.5), 13, 20, 1.2, GRAPH)
    for f, name in ((lambda x: x, '电力'), (lambda x: W - x, '补给')):
        s.tab([(f(x), y) for x, y in ((12.8, 54), (48.6, 18.2), (49.6, 18.2), (49.6, 54))], 20)
        s.write(name, f(37.4), 45.8, 9.5, WHITE, 0.88, spacing=0.02)
    for x, y in ((cut + 8, 55.6), (W - 74, 55.6)):
        s.screw(x, y, 2.0, x)
        s.run(x + 0.4, y + 2, 5, 1.5, 0.7)
    b = s.poly(body)
    s.chafe(np.maximum(0.60 * s.edge(b, 5, x=(34, 30)), 0.55 * s.edge(b, 4, x=(270, 60))))
    s.chafe(0.60 * s.edge(b, 5, x=(W - 60, 40)))
    s.rub(30, 22, 18, 16, 0.42)
    s.rub(W - 34, 20, 20, 16, 0.5)
    s.scuff(W - 36, 22, 20, 14, 40)
    s.smear(W - 30, 28, 24, 9, 0.78, 0.7)
    s.smear(300, 54, 120, 3, 0.0, 0.6)
    s.silt(np.where(s.y > 47, np.abs(s.y - 52.8) - 0.3, 9), 0.4)
    rgb, a = s.finish()
    kit.keep('pod', *s.drop(rgb, a, body))


def rail_strip(s):
    s.facet(92 - s.x, 0, 8, 4.5, ALU)
    s.lacquer([(107.4, -20), (107.4, 90)], 1.3)


def mounts(name):
    def f(kit):
        s = Desk(112, 62, 50 + len(name))
        rail_strip(s)
        if name == 'rail':
            for y in (15.5, 46.5):
                s.screw(100.5, y, 2.0, y)
            return kit.keep(name, *s.finish(sheen=0))
        sw = name == 'mount_sw'
        s.facet(s.box(3, 1, 103, 61, 8), 5, 15, 3.0, RED if sw else ALU)
        pane(s, 10, 8, 96, 54, 15, (0, 0, 0, 0), 2.6, GRAPH, 4)
        kit.keep(name, *s.finish(sheen=0))
    return f


for n in ('mount', 'mount_sw', 'rail'):
    PARTS[n] = mounts(n)


@part
def rack(kit):
    s = Desk(112, 12, 52)
    s.facet(s.poly([(92, 40), (92, 11), (101, 2), (150, 2), (150, 40)]), 0, 8, 4.5, ALU)
    s.lacquer([(107.4, 30), (107.4, 12.2), (110, 9.6), (120, 9.6)], 1.3)
    kit.keep('rack', *s.finish(sheen=0))


def rims(name):
    def f(kit):
        w, h = 164, 134
        s = Desk(w, h, 61)
        on, down = name == 'rim_on', name == 'rim_in'
        z0, z1 = (3, 0) if down else (0, 5)
        s.facet(s.box(0.4, 0.4, w - .4, h - .4, 5.5), z0, z1, 1.5, LIT if on else FRAME)
        s.facet(s.box(3.6, 3.6, w - 3.6, h - 3.6, 4.6), z1, z1 - 3.5, 1.2, DULL)
        rgb, a = s.finish(sheen=0, light=1.02 if on else 0.75 if down else 0.95, dirt=0.2 if on else 0.5, polish=0.16 if not on else 0.0)
        hole = 1 - np.clip(s.box(4.2, 4.2, w - 4.2, h - 4.2, 4.4) * S + 0.5, 0, 1)
        d = np.minimum(np.minimum(s.x - 4.2, w - 4.2 - s.x) * 1.4, np.minimum((s.y - 4.2) * (0.4 if down else 0.8), (h - 4.2 - s.y) * 2))
        dim = 0.6 * np.exp(-np.clip(d, 0, None) / 1.8)
        kit.keep(name, rgb * (1 - hole[..., None]), a * (1 - hole) + dim * hole)
    return f


for n in ('rim', 'rim_on', 'rim_in'):
    PARTS[n] = rims(n)


def buttons(name):
    def f(kit):
        down, key = name.endswith('_in'), name.startswith('key')
        w, h = (170, 34) if key else (116, 72)
        c, e = (4, 2.2) if key else (6, 3.0)
        s = Desk(w, h, 81 + key)
        s.facet(s.box(0.3, 0.3, w - .3, h - .3, c + .6), 0, 0.4, 1, HOLE)
        s.facet(s.box(1.6, 1.6, w - 1.6, h - 1.6, c), 0, -3 if down else 7, e, KEY)
        if not down:
            s.rub(w * 0.5, h * 0.5, w * 0.36, h * 0.36, 0.12)
            s.chafe(0.56 * s.edge(s.box(1.6, 1.6, w - 1.6, h - 1.6, c), e * 0.9), 6.0)
        lit = s.cover(np.abs(s.box(5, 5, w - 5, h - 5, c - 2)) - 0.45) * ramp(s.y, h - 12, h - 5) if down else 0 * s.x
        rgb, a = s.finish(sheen=0, light=0.72 if down else 1.0, dirt=0.6, polish=0.42, glow=lit[..., None] * hexc(0xffb43c) * 0.6)
        kit.keep(name, rgb, a)
    return f


for n in ('btn', 'btn_in', 'key', 'key_in'):
    PARTS[n] = buttons(n)


def blanks(name):
    def f(kit):
        w, h = 116, 72
        s = Desk(w, h, 87 + len(name))
        s.facet(s.box(0.6, 0.6, w - .6, h - .6, 5.5), 0, 3, 1.6, DULL)
        if name == 'blank':
            s.ribs(s.box(12, 11, w - 12, h - 11, 5), s.y - 11, 7, 0.6, 3, DULL, 0.62, 0.45)
        else:
            for x, y in ((8, 8), (w - 8, h - 8), (8, h - 8), (w - 8, 8)):
                s.screw(x, y, 1.9, x)
        s.silt(np.abs(s.y - h + 5.5) - 0.3, 0.45)
        s.rub(w - 6 if name == 'blank' else 6, 5, 12, 5, 0.45)
        kit.keep(name, *s.finish(sheen=0, light=0.85, dirt=2.0))
    return f


for n in ('blank', 'blank_b'):
    PARTS[n] = blanks(n)


@part
def plate(kit):
    w, h = 760, 40
    s = Desk(w, h, 71)
    s.facet(s.box(1, 1, w - 1, h - 1, (4, 4, 13, 13)), 0, 10, 2.6, ALU)
    pane(s, 9, 8, w - 9, 30, 10, (0, 0, 8, 8), 1.6, GRAPH, 5)
    half = [(5.4, -9), (5.4, 24.2), (15.8, 34.6)]
    s.lacquer(half + [(w - x, y) for x, y in half[::-1]], 1.0)
    s.rub(90, h, 60, 3, 0.4)
    s.rub(w - 60, h, 50, 3, 0.4)
    kit.keep('plate', *s.finish(sheen=0, joint=w / 2))


STYLE = dict(
    map_size=(MAP_W, MAP_H), map_glass=(13, 62, 229, 278), map_keys=(9, 17, 212, 45),
    card_size=(CARD_W, CARD_H), card_glass=(37, 37, 452, 168),
    lip=(LIP,), well=(16, 28, 16, 155),
    pod_size=(POD_W, POD_H), pod_sink=(SINK,),
    pod_power=(62, 21, 218, 48), pod_money=(235, 18.5, 437, 49), pod_supply=(454, 21, 610, 48),
    meter='strip', scan=(0,),
    text=0xeaf1f4, dim=0xa8b5bd, line=0x4c5962, gold=0xffca4c, good=0x55dca6, warn=0xf0b84c, bad=0xff5b4d,
    glass=0x0a1016, name=0x86c2f4,
)


def open_kit(out):
    return Kit('china', out, **STYLE)

if __name__ == '__main__':
    kit = open_kit(sys.argv[1])
    for paint in PARTS.values():
        paint(kit)
    kit.pack()
