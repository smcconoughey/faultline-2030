# Painted steel, drawn from nothing: parts are stacked as heights and materials,
# then lit once from the upper left. Units are interface points; S pixels each.
import numpy as np
from scipy import ndimage as nd

S = 2


def hexc(v):
    return np.array([(v >> 16) & 255, (v >> 8) & 255, v & 255], np.float32) / 255


def ease(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def ramp(x, a, b):
    return ease((x - a) / (b - a))


def fbm(rng, shape, first, octaves=4, wrap=False):
    """Soft noise, 0 to 1; `first` is the size of its largest blotches in pixels."""
    out, amp, tot = np.zeros(shape, np.float32), 1.0, 0.0
    for o in range(octaves):
        s = max(first / 2 ** o, 0.6)
        n = nd.gaussian_filter(rng.standard_normal(shape).astype(np.float32), s / 2.2, mode=('nearest', 'wrap') if wrap else 'nearest')
        out += amp * n / (n.std() + 1e-6)
        tot += amp * amp
        amp *= 0.6
    return np.clip(0.5 + out / np.sqrt(tot) * 0.2, 0, 1)


class Mat:
    def __init__(self, col, metal=0.0, gloss=0.25, chips=1.0, glow=0.0, dirt=1.0):
        self.col, self.metal, self.gloss, self.chips, self.glow, self.dirt = hexc(col), metal, gloss, chips, glow, dirt


TAN = Mat(0x8a7c5d, 0.0, 0.20)
SAND = Mat(0xa08e6c, 0.0, 0.20)
GREEN = Mat(0x525a4a, 0.0, 0.25)
BLACK = Mat(0x2b2d2b, 0.15, 0.45, 0.62)
STEEL = Mat(0x7d7f7c, 0.9, 0.6, 0.0)
DARK = Mat(0x3b3d3c, 0.8, 0.5, 0.0)
RUBBER = Mat(0x191a19, 0.0, 0.35, 0.0)
GLASS = Mat(0x0b0f0c, 0.0, 0.3, 0.0, dirt=0.25)
HOLE = Mat(0x050605, 0.0, 0.1, 0.0)
BRASS = Mat(0x9a7b3a, 0.8, 0.6, 0.0)


class Sheet:
    def __init__(self, w, h, seed=1, wrap=False):
        self.w, self.h, self.wrap = w, h, wrap
        self.shape = (round(h * S), round(w * S))
        y, x = np.mgrid[0:self.shape[0], 0:self.shape[1]].astype(np.float32)
        self.x, self.y = (x + 0.5) / S, (y + 0.5) / S
        self.rng = np.random.default_rng(seed)
        z = lambda *a: np.zeros(self.shape + a, np.float32)
        self.H, self.A, self.col = z(), z(), z(3)
        self.metal, self.gloss, self.chips, self.dirt = z(), z(), z(), z()
        self.ink = z(4)
        self.extra, self.worn = z(), z()

    def fbm(self, first, octaves=4):
        return fbm(self.rng, self.shape, first * S, octaves, self.wrap)

    # ---- shapes: signed distance, negative inside ----
    def rect(self, x0, y0, x1, y1, r=0.0):
        cx, cy, hx, hy = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 - r, (y1 - y0) / 2 - r
        dx, dy = np.abs(self.x - cx) - hx, np.abs(self.y - cy) - hy
        return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - r

    def circle(self, cx, cy, r):
        return np.hypot(self.x - cx, self.y - cy) - r

    def poly(self, pts, r=0.0):
        pts = np.array(pts, np.float32)
        d = np.full(self.shape, 1e9, np.float32)
        inside = np.zeros(self.shape, bool)
        for (ax, ay), (bx, by) in zip(pts, np.roll(pts, -1, 0)):
            ex, ey = bx - ax, by - ay
            wx, wy = self.x - ax, self.y - ay
            t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey + 1e-9), 0, 1)
            d = np.minimum(d, np.hypot(wx - ex * t, wy - ey * t))
            c = (ay > self.y) != (by > self.y)
            with np.errstate(divide='ignore', invalid='ignore'):
                inside ^= c & (self.x < (bx - ax) * (self.y - ay) / (by - ay + 1e-12) + ax)
        return np.where(inside, -d, d) - r

    def path(self, pts):
        """Distance to a line of points, and how far along it the nearest one is."""
        d, along, run = np.full(self.shape, 1e9, np.float32), np.zeros(self.shape, np.float32), 0.0
        for (ax, ay), (bx, by) in zip(pts[:-1], pts[1:]):
            ex, ey = bx - ax, by - ay
            ln = float(np.hypot(ex, ey)) + 1e-9
            t = np.clip(((self.x - ax) * ex + (self.y - ay) * ey) / (ln * ln), 0, 1)
            q = np.hypot(self.x - ax - ex * t, self.y - ay - ey * t)
            near = q < d
            d = np.where(near, q, d)
            along = np.where(near, run + t * ln, along)
            run += ln
        return d, along

    # ---- parts ----
    def lay(self, cover, height, m, solid=True):
        c = cover[..., None]
        self.H += (height - self.H) * cover
        self.col += (m.col - self.col) * c
        for k in ('metal', 'gloss', 'chips', 'dirt'):
            a = getattr(self, k)
            a += (getattr(m, k) - a) * cover
        self.ink *= 1 - c
        if solid:
            self.A = np.maximum(self.A, cover)

    def cover(self, d):
        return np.clip(0.5 - d * S, 0, 1)

    def slab(self, d, z0, z1, bevel, m):
        """A plate standing from z0 to z1 with a bevelled edge (z1 below z0: a hole)."""
        t = np.clip(-d / bevel, 0, 1)
        self.lay(self.cover(d), z0 + (z1 - z0) * np.sin(t * np.pi / 2), m)

    def groove(self, d, w, depth):
        self.H -= depth * np.exp(-(d / w) ** 2)
        self.extra = np.maximum(self.extra, 0.55 * np.exp(-(d / w) ** 2))

    def rub(self, cx, cy, rx, ry, a=0.35):
        """Where hands and boots go, the paint goes."""
        self.worn += a * np.exp(-((self.x - cx) / rx) ** 2 - ((self.y - cy) / ry) ** 2)

    def dent(self, cx, cy, r, depth, tall=1.0):
        d = np.hypot(self.x - cx, (self.y - cy) / tall) / r
        self.H -= depth * np.exp(-d ** 2) * self.A
        self.worn += 0.22 * np.exp(-((d - 1) / 0.3) ** 2)

    def nick(self, d, cx, cy, r, depth):
        """A shape with its edge knocked in at one place."""
        return d + depth * np.exp(-((self.x - cx) ** 2 + (self.y - cy) ** 2) / (r * r))

    def bolt(self, cx, cy, r=3.2, z=2.0, m=STEEL, kind='hex'):
        x0, x1 = int(max(0, (cx - r * 3) * S)), int((cx + r * 3) * S) + 1
        y0, y1 = int(max(0, (cy - r * 3) * S)), int((cy + r * 3) * S) + 1
        w = np.s_[y0:y1, x0:x1]
        if self.x[w].size == 0:
            return
        base = float(np.median(self.H[w]))
        d = np.hypot(self.x[w] - cx, self.y[w] - cy)
        a = np.arctan2(self.y[w] - cy, self.x[w] - cx) + self.rng.uniform(0, 3)
        # Washer, head, socket.
        self.part(w, d - r * 1.35, base, base + z * 0.25, 0.5, DARK)
        t = np.clip((r - d) / (r * 0.45), 0, 1)
        self.part(w, d - r, 0, 0, 1, m, base + z * 0.25 + z * np.sin(t * np.pi / 2))
        if kind == 'hex':
            k = np.pi / 3
            q = d * np.cos((a % k) - k / 2)
            self.part(w, q - r * 0.46, 0, 0, 1, HOLE, base + z * 0.2 + 0 * d)
        else:
            q = np.abs(d * np.sin(a))
            self.part(w, np.maximum(q - r * 0.16, d - r * 0.86), 0, 0, 1, HOLE, base + z * 0.5 + 0 * d)

    def part(self, w, d, z0, z1, bevel, m, height=None):
        cov = np.clip(0.5 - d * S, 0, 1) * (self.A[w] > 0.5)
        if height is None:
            height = z0 + (z1 - z0) * np.sin(np.clip(-d / bevel, 0, 1) * np.pi / 2)
        self.H[w] += (height - self.H[w]) * cov
        self.col[w] += (m.col - self.col[w]) * cov[..., None]
        for k in ('metal', 'gloss', 'chips', 'dirt'):
            a = getattr(self, k)
            a[w] += (getattr(m, k) - a[w]) * cov

    def tube(self, pts, r, z, m, ribs=0.0, every=3.0, depth=0.5):
        d, along = self.path(pts)
        h = z + np.sqrt(np.maximum(r * r - d * d, 0))
        if ribs:
            h += depth * np.sin(along * 2 * np.pi / every)
        self.lay(self.cover(d - r), h, m)

    def bezier(self, a, b, c, d, n=28):
        t = np.linspace(0, 1, n)[:, None]
        a, b, c, d = (np.array(p, np.float32) for p in (a, b, c, d))
        return ((1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t * t * c + t ** 3 * d).tolist()

    def paint(self, mask, col, a=1.0):
        """Stencil paint over what is there: worn with the rest."""
        c = (mask * a)[..., None]
        self.ink[..., :3] = self.ink[..., :3] * (1 - c) + hexc(col) * c
        self.ink[..., 3] = np.maximum(self.ink[..., 3], mask * a)

    def text(self, font, s, x, y, size, col, a=0.85, anchor='lm', spacing=0.0, turn=0):
        from PIL import Image, ImageDraw, ImageFont
        f = ImageFont.truetype(font, round(size * S))
        im = Image.new('L', (self.shape[1], self.shape[0]))
        d = ImageDraw.Draw(im)
        if turn:
            w = Image.new('L', (int(f.getlength(s) + 8), int(size * S * 1.6)))
            ImageDraw.Draw(w).text((4, w.height / 2), s, font=f, fill=255, anchor='lm')
            w = w.rotate(turn, expand=True)
            im.paste(w, (round(x * S - w.width / 2), round(y * S - w.height / 2)))
        else:
            wide = sum(f.getlength(c) + spacing * size * S for c in s) - spacing * size * S
            px = x * S - (wide / 2 if anchor[0] == 'm' else wide if anchor[0] == 'r' else 0)
            for c in s:
                d.text((px, y * S), c, font=f, fill=255, anchor='l' + anchor[1])
                px += f.getlength(c) + spacing * size * S
        self.paint(np.asarray(im, np.float32) / 255, col, a)

    def hazard(self, d, a=0xc79a2c, b=0x1c1c1a, w=7.0):
        c = self.cover(d)
        s = np.clip((np.abs(((self.x + self.y) / w) % 2 - 1) - 0.5) * w * S + 0.5, 0, 1)
        self.chips *= 1 - 0.8 * c
        self.paint(c, b)
        self.paint(c * s, a)

    def scratches(self, n, length=(6, 40)):
        from PIL import Image, ImageDraw
        k = 2
        im = Image.new('L', (self.shape[1] * k, self.shape[0] * k))
        d = ImageDraw.Draw(im)
        for _ in range(n):
            x, y = self.rng.uniform(0, im.width), self.rng.uniform(0, im.height)
            a = self.rng.normal(0.35, 0.5) if self.rng.random() < 0.7 else self.rng.uniform(0, np.pi)
            ln = self.rng.uniform(*length) * S * k
            pts = [(x, y)]
            for _ in range(5):
                a += self.rng.normal(0, 0.05)
                x, y = x + np.cos(a) * ln / 5, y + np.sin(a) * ln / 5
                pts.append((x, y))
            v = int(self.rng.uniform(60, 255))
            d.line(pts, fill=v, width=1 if self.rng.random() < 0.8 else 2)
        return np.asarray(im.resize((self.shape[1], self.shape[0]), Image.BOX), np.float32) / 255

    # ---- light ----
    def render(self, wear=1.0, dirt=1.0, scratch=1.0, light=1.0):
        md = ('nearest', 'wrap') if self.wrap else 'nearest'
        g = lambda a, s: nd.gaussian_filter(a, s * S, mode=md)
        # Off the edge of the part the world is far below, so its rim is a rim.
        H = np.where(self.A > 0.02, self.H, 0)
        blot, fine, grit = self.fbm(40, 4), self.fbm(5, 4), self.fbm(1.2, 2)
        edge = np.clip(H - g(H, 1.3), 0, None) / 0.9 + 0.7 * np.clip(H - g(H, 3.2), 0, None) / 2.4
        sc = self.scratches(int(self.w * self.h / 230 * scratch))
        rough = np.clip(self.dirt * 1.4 - 0.4, 0, 1)
        # Paint gone to steel on edges, in chips; a dark rim of primer round it.
        k = edge * (0.12 + 1.5 * fine * (0.35 + 0.9 * ramp(blot, 0.35, 0.7))) + 0.5 * sc * (blot > 0.5) + 0.25 * (fine - 0.5) * blot
        k = (k + self.worn * (0.25 + 1.5 * fine)) * wear
        bare = ramp(k, 0.46, 0.55) * self.chips
        primer = ramp(k, 0.33, 0.44) * self.chips * (1 - bare)
        col = self.col * (1 + rough * (0.34 * (blot - 0.5) + 0.14 * (grit - 0.5)))[..., None]
        ink = self.ink[..., 3] * ramp(fine * 0.75 + grit * 0.35 - sc * 0.9 - self.worn * 0.6, 0.12, 0.30)
        col += (self.ink[..., :3] * (0.9 + 0.2 * grit[..., None]) - col) * ink[..., None]
        col += (col * 1.28 + 0.03 - col) * (np.clip(sc * 1.2, 0, 1) * self.chips * (1 - bare))[..., None]
        col += (hexc(0x43291b) - col) * primer[..., None] * 0.8
        rust = ramp(self.fbm(9, 4), 0.52, 0.72)
        steel = hexc(0x8b8c88) * (0.75 + 0.4 * grit[..., None])
        steel += (hexc(0x6e4a30) - steel) * 0.6 * rust[..., None]
        col += (steel - col) * bare[..., None]
        metal = self.metal + (0.85 * (1 - 0.6 * rust) - self.metal) * bare
        gloss = self.gloss + (0.55 - self.gloss) * bare
        H = H - 0.35 * bare - 0.18 * primer + rough * (0.12 * (grit - 0.5) * (1 - metal) + 0.05 * (fine - 0.5))
        # Shade: what stands around it, and what it throws.
        far = np.clip(g(H, 7) - H, 0, None) / 9 + np.clip(g(H, 2) - H, 0, None) / 3.2
        ao = np.exp(-1.25 * far) * (1 - self.extra * 0.6)
        lx, ly, lz = -0.42, -0.72, 0.62
        shade = np.zeros(self.shape, np.float32)
        for i in range(1, 15):
            t = i * 0.8
            up = nd.shift(H, (-ly * t * S, -lx * t * S), order=1, mode='grid-wrap' if self.wrap else 'nearest')
            if self.wrap:
                up[:int(-ly * t * S)] = H[0]
            shade = np.maximum(shade, np.clip((up - H - t * lz * 1.05) / (0.5 + 0.12 * t), 0, 1))
        shade = g(shade, 0.35)
        # Grime sits in corners and runs down with the rain from what stands
        # proud; dust settles on whatever faces up.
        fall = lambda src, n: nd.uniform_filter1d(src, n * S, axis=0, origin=-(n * S // 2 - 1), mode='nearest')
        run = fall(np.clip(edge - 0.3, 0, 1) * (self.fbm(2.0, 2) > 0.52), 26) + 0.8 * fall(bare * (self.fbm(1.6, 2) > 0.6), 14)
        muck = np.clip((1 - ao) * (0.45 + fine) + run * 1.1 * fine + 0.4 * ramp(blot, 0.52, 0.85), 0, 1) * self.dirt * dirt
        col = col * (1 - 0.62 * muck[..., None]) + hexc(0x4a3a28) * 0.32 * muck[..., None]
        dust = np.clip((1 - ao) * 1.4 - 0.15, 0, 1) * ramp(self.fbm(14, 4), 0.42, 0.7) * self.dirt * dirt
        col += (hexc(0xa3906a) * (0.8 + 0.3 * grit[..., None]) - col) * 0.42 * dust[..., None]
        gy, gx = np.gradient(H, 1 / S)
        n = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * n, -gy * n, n
        dif = np.clip(nx * lx + ny * ly + nz * lz, 0, 1)
        hx, hy, hz = lx, ly, lz + 1
        hl = np.sqrt(hx * hx + hy * hy + hz * hz)
        nh = np.clip((nx * hx + ny * hy + nz * hz) / hl, 0, 1)
        p = 6 + 70 * gloss ** 2
        spec = nh ** p * (0.06 + gloss * 0.75) * (1 - 0.7 * muck)
        # A cab's light: bright above, floor-dark below.
        sky = 0.5 - 0.5 * ny
        env = ramp(sky, 0.35, 0.95)
        lit = (1 - shade * 0.82)
        out = col * ((0.34 + 0.26 * sky) * ao + 1.02 * dif * lit * (0.35 + 0.65 * ao))[..., None] * (1 - 0.35 * metal[..., None])
        tint = 0.35 + (col - 0.35) * 0.8
        out += (spec * lit)[..., None] * (1 + (tint * 1.6 - 1) * metal[..., None]) * 0.75
        out += (metal * (0.10 + 0.55 * env) * ao * (0.35 + 0.65 * lit))[..., None] * tint * 0.75
        out = np.clip(out * light, 0, 1.4)
        out = out / (1 + 0.18 * out) * 1.10
        return np.clip(out, 0, 1), self.A.copy()


def image(rgb, a):
    from PIL import Image
    v = np.dstack([rgb, a[..., None] if a.ndim == 2 else a])
    return Image.fromarray((np.clip(v, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGBA')
