#!/usr/bin/env python3
"""Foliage atlas of the desktop client, 4 x 4 tiles of 256 px (TILE in src/models_world.js), laid out from
photo-scanned twigs, leaves and grasses by Poly Haven (CC0). Near neutral: vertex colours set the species.
    python3 tools/leaf_atlas.py <folder with the scans> <old leaf.rgba.gz> <out leaf.rgba.gz>
The scans are 2k maps from polyhaven.com/a/<id>, saved as <id>.<map>.jpg and .png; CREDITS.md lists them.
Tiles without a scan are taken over from the old atlas. A fourth argument picks single tiles: 1,13."""
import gzip, math, random, struct, sys
import numpy as np
from PIL import Image, ImageFilter, ImageDraw

SRC, OLD, OUT = sys.argv[1:4]
S = 1024          # a tile while it is being laid out
T = 256
rnd = random.Random(7)
rr = rnd.uniform


def scan(name, colour, alpha, ext='jpg'):
    c = Image.open(f'{SRC}/{name}.{colour}.{ext}').convert('RGB')
    a = Image.open(f'{SRC}/{name}.{alpha}.png').convert('L').resize(c.size)
    c.putalpha(a)
    return c


def cut(im, box, base, k=2.048, clean=False):
    """A piece turned so that its foot is at the middle of the left edge and it grows to the right."""
    x0, y0, x1, y1 = [int(v * k) for v in box]
    p = im.crop((x0, y0, x1, y1))
    if clean:                       # the baker's black margins
        a = np.array(p).astype(np.int32)
        dark = a[..., :3].max(-1) < 46
        a[..., 3][dark] = 0
        p = Image.fromarray(a.astype(np.uint8), 'RGBA').filter(ImageFilter.MedianFilter(3))
    return p, ((base[0] * k - x0), (base[1] * k - y0))


def lay(canvas, piece, at, ang, length, light=1.0, squash=1.0, up=-90.0, shadow=.55):
    """Put a piece with its foot at `at`, pointing `ang` degrees (0 right, 90 down), `length` px long."""
    im, foot = piece
    long = max(im.size)
    s = length / long
    w, h = max(2, int(im.width * s)), max(2, int(im.height * s * squash))
    q = im.resize((w, h), Image.LANCZOS)
    fx, fy = foot[0] * s, foot[1] * s * squash
    # onto a square that holds it at any angle, its foot in the middle
    R = int(math.hypot(w, h)) + 4
    big = Image.new('RGBA', (2 * R, 2 * R))
    big.paste(q, (int(R - fx), int(R - fy)))
    big = big.rotate(-(ang - up), Image.BICUBIC)
    if light != 1.0:
        a = np.array(big).astype(np.float32)
        a[..., :3] *= light
        big = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), 'RGBA')
    x, y = int(at[0] - R), int(at[1] - R)
    if shadow:
        sh = Image.new('RGBA', big.size, (10, 14, 6, 0))
        sh.putalpha(big.getchannel('A').filter(ImageFilter.GaussianBlur(5)).point(lambda v: int(v * shadow)))
        under = canvas.getchannel('A')
        layer = Image.new('RGBA', canvas.size)
        layer.paste(sh, (x + 3, y + 7))
        # shade falls on what is there already, not on the sky
        m = np.minimum(np.array(layer.getchannel('A')), np.array(under))
        layer.putalpha(Image.fromarray(m))
        canvas.alpha_composite(layer)
    layer = Image.new('RGBA', canvas.size)
    layer.paste(big, (x, y))
    canvas.alpha_composite(layer)


fir = scan('fir_tree_01', 'twig_diff', 'twig_alpha')
FIR = [cut(fir, b, f) for b, f in [((185, 40, 435, 315), (305, 312)), ((535, 95, 590, 230), (558, 228)), ((650, 38, 940, 372), (808, 368)),
       ((493, 258, 635, 402), (540, 398)), ((303, 398, 642, 778), (483, 775)), ((632, 450, 960, 832), (789, 830))]]
pine = scan('pine_tree_01', 'twig_diff', 'twig_alpha')
PINE = [cut(pine, (40, 40, 210, 445), (137, 440))]
fern = scan('fern_02', 'Diffuse', 'Alpha')
FERN = [cut(fern, b, f) for b, f in [((90, 105, 235, 945), (165, 940)), ((315, 20, 455, 765), (400, 760)), ((720, 105, 840, 850), (785, 845))]]
sm = scan('shrub_04', 'Diffuse', 'Alpha')
SMALL = [cut(sm, b, f) for b, f in [((135, 95, 225, 320), (145, 315)), ((525, 75, 612, 385), (565, 380)), ((430, 400, 535, 630), (505, 625)), ((605, 385, 695, 580), (675, 575)),
         ((225, 640, 330, 925), (290, 920)), ((375, 695, 475, 905), (445, 900)), ((550, 685, 640, 870), (620, 868)), ((50, 720, 145, 945), (65, 940))]]
lo = scan('searsia_lucida', 'Diffuse', 'Alpha')
OVAL = [cut(lo, b, f) for b, f in [((50, 70, 195, 210), (185, 205)), ((280, 135, 445, 245), (440, 145)), ((495, 20, 590, 205), (520, 200)), ((30, 205, 175, 390), (160, 385)),
        ((180, 230, 325, 395), (310, 390)), ((360, 225, 500, 385), (490, 235))]]
nar = scan('shrub_02', 'Diffuse', 'Alpha')
NARROW = [cut(nar, b, f) for b, f in [((170, 285, 312, 850), (270, 845)), ((515, 310, 625, 850), (570, 845)), ((680, 405, 780, 825), (775, 820)), ((820, 370, 930, 825), (925, 820)), ((705, 20, 780, 420), (765, 415))]]
isl = scan('island_tree_01', 'leaves_diff', 'leaves_alpha')
BIG = [cut(isl, b, f) for b, f in [((10, 30, 150, 400), (95, 395)), ((165, 20, 340, 395), (275, 390)), ((515, 40, 645, 365), (595, 360)), ((690, 15, 820, 420), (755, 415)), ((15, 630, 185, 985), (90, 980)), ((215, 580, 355, 995), (320, 990))]]
gr = scan('grass_medium_01', 'Diffuse', 'Alpha')
dry = scan('grass_medium_01', 'dry_diff', 'Alpha')
TUFT = [((190, 742, 500, 880), (345, 880)), ((588, 752, 822, 852), (690, 852)), ((25, 868, 198, 975), (95, 975)), ((242, 885, 500, 985), (360, 985)), ((575, 860, 750, 988), (665, 988))]
HEAD = [((520, 305, 582, 600), (552, 598)), ((678, 280, 706, 560), (694, 556)), ((940, 225, 995, 555), (955, 553)), ((838, 10, 905, 165), (855, 163)), ((915, 10, 978, 215), (926, 212))]


def heading(piece):
    """Degrees a piece grows at, from its foot to the middle of what it covers."""
    im, f = piece
    a = np.array(im.getchannel('A')) > 90
    y, x = np.nonzero(a)
    return math.degrees(math.atan2(y.mean() - f[1], x.mean() - f[0]))


def put(cv, piece, at, ang, length, **k):
    lay(cv, piece, at, ang, length, up=heading(piece), **k)


def tile():
    return Image.new('RGBA', (S, S))


def stem(cv, pts, w, col=(86, 72, 52)):
    d = ImageDraw.Draw(cv)
    for i in range(len(pts) - 1):
        d.line([pts[i], pts[i + 1]], fill=col + (255,), width=max(2, int(w * (1 - .7 * i / len(pts)))))


def axis(t):
    return (S * .97 * t, S / 2 + math.sin(t * 5) * 14)


def bough():
    """A whole spruce bough: stem along x, side twigs swept forward, long ones near the trunk."""
    cv = tile()
    twigs = []
    n = 9
    for i in range(n):
        t = .04 + i * .098
        for s in (-1, 1):
            u = t + (.06 if s > 0 else 0) + rr(-.012, .012)
            L = (S * .46) * min(1, .6 + u * 2.4) * (1 - max(0, u - .16) / .84 * .84) * rr(.72, 1.14)
            twigs.append((u, s, s * rr(40, 56) * (1 - .22 * u), L))
    for (u, s, a, L) in twigs[::2]:                               # a dark layer below, seen between the twigs
        put(cv, FIR[rnd.choice([0, 2, 5])], axis(max(0, u - .04)), a * 1.08, L * .84, light=.34, shadow=0)
    stem(cv, [axis(i / 12) for i in range(13)], 15)
    thin = slim(FIR[1], .62)
    for (u, s, a, L) in twigs:
        lit = rr(.9, 1.2)
        put(cv, thin, axis(u), a, L, light=lit, shadow=.8)
        p = axis(u)
        for q, da in ((.3, 34), (.34, -34), (.58, 28), (.6, -28)):  # its own shoots, shorter toward the tip
            at = (p[0] + math.cos(math.radians(a)) * L * q, p[1] + math.sin(math.radians(a)) * L * q)
            put(cv, thin, at, a + da, L * (.52 - q * .42), light=lit * .94, shadow=.5)
    for t in (.36, .52, .66, .78):
        put(cv, thin, axis(t), rr(-7, 7), S * .22, light=1.2, shadow=.6)
    return cv, twigs


def slim(piece, k):
    im, f = piece
    return im.resize((max(2, int(im.width * k)), im.height), Image.LANCZOS), (f[0] * k, f[1])


def snowed(cv, twigs):
    """Snow lying along the twigs of a bough, needles showing at the tips and in the gaps."""
    a = np.array(cv).astype(np.float32)
    al = a[..., 3] / 255
    blur = lambda m, r: np.array(Image.fromarray((np.clip(m, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255
    top = Image.new('L', (S, S))
    d = ImageDraw.Draw(top)
    def pad(p, ang, L, w):
        """One twig's load: lumps that overlap, thinning out toward the tip."""
        k = 0.0
        while k < 1:
            r = w * (1 - .55 * k) * rr(.72, 1.2)
            if rnd.random() < .9:
                x, y = p[0] + math.cos(math.radians(ang)) * L * k + rr(-5, 5), p[1] + math.sin(math.radians(ang)) * L * k + rr(-5, 5)
                d.ellipse((x - r, y - r, x + r, y + r), fill=255)
            k += w * .6 / L
    for t, s, ang, L in twigs:
        p = axis(t)
        pad((p[0] + math.cos(math.radians(ang)) * L * .1, p[1] + math.sin(math.radians(ang)) * L * .1), ang, L * .7, 21)
        for q, da in ((.42, 38), (.42, -38)):
            pad((p[0] + math.cos(math.radians(ang)) * L * q, p[1] + math.sin(math.radians(ang)) * L * q), ang + da, L * .26, 13)
    pad(axis(.1), 0, S * .74, 30)
    cover = blur(np.array(top).astype(np.float32) / 255, 7)
    cover = np.clip((cover - .42) / .2, 0, 1)
    thick = blur(np.array(top).astype(np.float32) / 255, 13) * .6 + blur(cover, 5) * .4
    gy, gx = np.gradient(thick)
    lit = np.clip(.86 + thick * .12 - (gx * .4 + gy) * 7, .5, 1.04)
    snow = np.stack([lit * .965, lit * .985, np.clip(lit + (1 - lit) * .2, 0, 1.05)], -1) * 238
    near = blur(cover, 8)
    need = (a[..., :3] * np.array([.86, .92, .92]) + np.array([14, 18, 22])) * (1 - .25 * near[..., None])
    c = need * (1 - cover[..., None]) + snow * cover[..., None]
    out = np.maximum(al, cover * (blur(al, 6) > .1))
    return Image.fromarray(np.dstack([np.clip(c, 0, 255), out * 255]).astype(np.uint8), 'RGBA')


def twig(cv, lib, at, ang, L, leaf, n, light, spread=52, bend=0.0, wood=7):
    """A shoot with leaves to either side by turns, and one at the end."""
    pts = []
    x, y = at
    a = ang
    for i in range(n + 1):
        pts.append((x, y))
        a += bend / n
        x += math.cos(math.radians(a)) * L / n
        y += math.sin(math.radians(a)) * L / n
    stem(cv, pts, wood)
    for i in range(n):
        k = 1 - .35 * i / n
        for s in (-1, 1) if i % 3 else (rnd.choice((-1, 1)),):
            put(cv, rnd.choice(lib), pts[i], a - bend * (1 - i / n) + s * rr(spread * .7, spread * 1.2), leaf * k * rr(.85, 1.2), light=light * rr(.78, 1.2), shadow=.6)
    put(cv, rnd.choice(lib), pts[-1], a, leaf * .8, light=light * 1.12)


def spray(lib, n0, L, leaf, n, spread=52, R=.27):
    """Shoots in every direction from feet strewn over the middle, in three layers: deep shade, half light, sun.
    No common centre, or every card reads as a star."""
    cv = tile()
    m = S / 2
    for k, (light, reach, cnt) in enumerate(((.42, 1.0, n0), (.72, .92, n0), (1.1, .74, n0))):
        off = rr(0, 360)
        for i in range(cnt):
            r = S * R * math.sqrt((i + .3) / cnt) * (1 - .12 * k)
            b = off + i * 137.5
            foot = (m + math.cos(math.radians(b)) * r, m + math.sin(math.radians(b)) * r)
            a = b + rr(-75, 75) + (180 if i % 3 == 1 else 0)          # every third one back over the middle
            twig(cv, lib, foot, a, L * reach * rr(.6, 1.1) * (1 - .45 * r / (S * R)), leaf * rr(.88, 1.12), n, light, bend=rr(-50, 50), spread=spread)
    return cv


def stand(parts):
    """Plants on the bottom edge of the tile: (piece, x, height, degrees from upright, light, widening)."""
    cv = tile()
    for piece, x, h, lean, light, wide in parts:
        im, f = piece
        s = h / im.height
        q = im.resize((max(2, int(im.width * s * wide)), max(2, int(h))), Image.LANCZOS)
        big = Image.new('RGBA', (S * 2, S * 2))
        big.paste(q, (int(S - f[0] * s * wide), int(S - f[1] * s)))
        big = big.rotate(-lean, Image.BICUBIC, center=(S, S))
        a = np.array(big).astype(np.float32)
        a[..., :3] *= light
        big = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), 'RGBA')
        layer = Image.new('RGBA', (S, S))
        layer.paste(big, (int(x - S), int(1018 - S)))
        cv.alpha_composite(layer)
    return cv


def thin(p, keep):
    """Every blade a little narrower: the alpha eaten back from the edge."""
    im, f = p
    a = np.array(im)
    al = Image.fromarray(a[..., 3]).filter(ImageFilter.GaussianBlur(1.6))
    a[..., 3] = np.clip((np.array(al).astype(np.float32) / 255 - keep) / .2, 0, 1) * 255
    return Image.fromarray(a, 'RGBA'), f


def grass():
    P = []
    src = [thin(cut(im, b, f, clean=True), .5) for im in (gr, dry) for b, f in TUFT]
    for light, h0, h1, n in ((.62, 640, 900, 3), (.95, 520, 760, 3), (1.15, 320, 520, 3)):
        for i in range(n):
            x = S * (.3 + .4 * (i + .5) / n) + rr(-50, 50)
            p = src[rnd.randrange(5)] if rnd.random() < .75 else src[5 + rnd.randrange(5)]
            P.append((p, x, rr(h0, h1), (x / S - .5) * 60 + rr(-6, 6), light * rr(.92, 1.08), rr(.42, .55)))
    return stand(P)


def weeds():
    tuft = [thin(cut(im, b, f, clean=True), .5) for im in (gr, dry) for b, f in TUFT]
    head = [cut(dry, b, f, clean=True) for b, f in HEAD]
    P = [(tuft[rnd.randrange(10)], S * (.36 + .09 * i), rr(380, 520), (i - 1.5) * 12, .75, .5) for i in range(4)]
    P += [(rnd.choice(head), S * (.32 + .36 * i / 11) + rr(-20, 20), rr(560, 980), (i / 11 - .5) * 52 + rr(-5, 5), rr(.8, 1.05), rr(.7, 1.0)) for i in range(12)]
    P += [(tuft[rnd.randrange(10)], S * (.4 + .12 * i), rr(220, 330), (i - 1) * 14, 1.0, .5) for i in range(3)]
    return stand(P)


def grain():
    """Standing corn seen from the side: straw below, nodding ears that close up into one surface on top."""
    head = [cut(dry, b, f, clean=True) for b, f in (HEAD[1], HEAD[2], HEAD[4])]
    cv = tile()
    for layer, (light, n, y0) in enumerate(((.5, 26, .02), (.78, 26, .06), (1.05, 24, .13))):
        for i in range(n):
            x = S * (i + rr(.1, .9)) / n
            y = S * (y0 + rr(0, .16))
            x1 = x + rr(-34, 34)
            stem(cv, [(x, S), ((x * 2 + x1) / 3, S * .6), (x1, y + 120)], 12, tuple(int(v * light) for v in (176, 150, 92)))
            a, q = -90 + rr(-24, 24), light * rr(.95, 1.2)
            # an ear: grains set in two rows, awns past them
            ex, ey = x1, y + 160
            for g in range(8):
                gx, gy = ex + math.cos(math.radians(a)) * g * 17, ey + math.sin(math.radians(a)) * g * 17
                d = ImageDraw.Draw(cv)
                for sd in (-1, 1):
                    ox, oy = math.cos(math.radians(a + 90 * sd)) * 7, math.sin(math.radians(a + 90 * sd)) * 7
                    c = tuple(int(min(255, v * q * rr(.82, 1.14))) for v in (206, 176, 112))
                    w = 9 * (1 - .05 * g)
                    d.ellipse((gx + ox - w, gy + oy - 13, gx + ox + w, gy + oy + 13), fill=c + (255,))
                    if g % 2:
                        b = a + sd * rr(8, 20)
                        d.line([(gx + ox, gy + oy), (gx + ox + math.cos(math.radians(b)) * 105, gy + oy + math.sin(math.radians(b)) * 105)], fill=c + (255,), width=5)
            put(cv, rnd.choice(head), (x1, y + 170), a, rr(150, 200), light=q * 1.1, shadow=0)
    return cv


def ferns():
    cv = tile()
    for light, n, reach in ((.62, 7, 1.0), (1.05, 6, .92)):
        for i in range(n):
            a = -90 + (i - (n - 1) / 2) * (150 / n) + rr(-6, 6)
            put(cv, rnd.choice(FERN), (S / 2 + (i - n / 2) * 16, S * .99), a, S * reach * rr(.82, .98), light=light * rr(.85, 1.2), squash=1.0)
    return cv


def bloom():
    """A sheet of blossom seen from above: many small loose heads, open between them, ragged at the rim."""
    cv = tile()
    rng = random.Random(3)
    heads = []
    while len(heads) < 210:
        x, y = rng.uniform(10, S - 10), rng.uniform(10, S - 10)
        r = math.hypot(x - S / 2, y - S / 2) / (S / 2)
        if r > .97 or rng.random() < (r - .55) * 1.6:
            continue
        heads.append((x, y, rng.random()))
    heads.sort(key=lambda h: h[2])
    d = ImageDraw.Draw(cv)
    for hx, hy, z in heads:
        n = rng.randrange(6, 12)
        R = 17 + 9 * z
        for k in range(n):
            a, r = k * 137.5 + z * 360, R * math.sqrt((k + .3) / n)
            fx, fy = hx + math.cos(math.radians(a)) * r, hy + math.sin(math.radians(a)) * r
            c = int(min(255, 236 * (.62 + .34 * z) * rng.uniform(.84, 1.12)))
            w, h = rng.uniform(4.5, 8), rng.uniform(4.5, 8)
            d.ellipse((fx - w, fy - h, fx + w, fy + h), fill=(c, c, int(c * .93), 255))
    return cv


def needles():
    """Tufts of long pine needles at the ends of short shoots."""
    cv = tile()
    m = S / 2
    for light, n, d in ((.45, 9, .3), (.8, 9, .27), (1.2, 8, .16)):
        off = rr(0, 360)
        for i in range(n):
            a = off + i * 137.5
            r = S * d * math.sqrt((i + .6) / n)
            c = (m + math.cos(math.radians(a)) * r, m + math.sin(math.radians(a)) * r)
            for k in range(3):
                put(cv, PINE[0], c, a + (k - 1) * 58 + rr(-15, 15), S * rr(.2, .27), light=light * rr(.85, 1.25), shadow=.5)
    return cv


def strands():
    cv = tile()
    for light, n in ((.6, 7), (1.05, 7)):
        for i in range(n):
            x = S * (.08 + .84 * (i + rr(.2, .8)) / n)
            L = S * rr(.62, .98)
            drift = rr(-.06, .06)
            pts = [(x + drift * L * t / 8 + math.sin(t) * 6, L * t / 8) for t in range(9)]
            stem(cv, pts, 6, (128, 116, 70))
            k = 0.0
            while k < 1:
                p = (x + drift * L * k + rr(-3, 3), L * k)
                put(cv, rnd.choice(NARROW), p, 90 + rnd.choice((-1, 1)) * rr(14, 40), rr(96, 140) * (1 - .3 * k), light=light * rr(.8, 1.25), shadow=.45)
                k += .034
    return cv


def shrink(cv):
    a = np.array(cv).astype(np.float32) / 255
    a[..., :3] *= a[..., 3:]
    n = S // T
    a = a.reshape(T, n, T, n, 4).mean((1, 3))
    a[..., :3] /= np.maximum(a[..., 3:], 1e-4)
    a[..., 3] = np.where(a[..., 3] < .12, 0, a[..., 3])
    return a


lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
srgb = lambda v: np.where(v <= .0031308, v * 12.92, 1.055 * np.maximum(v, 1e-9) ** (1 / 2.4) - .055)


def crisp(a, k=.55):
    """A little sharper after shrinking."""
    im = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8), 'RGBA')
    b = np.array(im.filter(ImageFilter.GaussianBlur(1.1))).astype(np.float32) / 255
    a = a.copy()
    a[..., :3] = np.clip(a[..., :3] + (a[..., :3] - b[..., :3]) * k * (b[..., 3:] > .6), 0, 1)
    return a


def match(a, old, chroma=.3, contrast=1.0):
    """The scan's light and shade in the mean colour the old tile had, so the species keep theirs."""
    w, wo = a[..., 3] > .4, old[..., 3] > .4
    L, O = lin(a[..., :3]), lin(old[..., :3])
    lum = L @ np.array([.2126, .7152, .0722])
    own = L / np.maximum(lum[..., None], 1e-4)
    own = own / own[w].mean(0)
    rel = (lum / lum[w].mean()) ** contrast
    rel /= rel[w].mean()
    c = O[wo].mean(0) * rel[..., None] * (1 + (own - 1) * chroma)
    out = a.copy()
    out[..., :3] = np.clip(srgb(np.clip(c, 0, 1)), 0, 1)
    return out


def bleed(a):
    """Colour carried out past the edge, so that no fringe shows in the smaller mips."""
    c, m = a[..., :3] * (a[..., 3:] > .3), (a[..., 3] > .3).astype(np.float32)
    for _ in range(24):
        cs, ms = np.zeros_like(c), np.zeros_like(m)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            cs += np.roll(c, (dy, dx), (0, 1))
            ms += np.roll(m, (dy, dx), (0, 1))
        new = (m == 0) & (ms > 0)
        c[new] = cs[new] / ms[new][:, None]
        m[new] = 1
    c[m == 0] = c[m > 0].mean(0)
    keep = a[..., 3:] > .3
    a[..., :3] = np.where(keep, a[..., :3], c)
    return a


raw = gzip.open(OLD).read()
W, H, N = struct.unpack('<3I', raw[:12])
old = np.frombuffer(raw[12:], np.uint8).reshape(H, W, 4).astype(np.float32) / 255
new = old.copy()
place = lambda i: ((0 if (i & 7) < 4 else 2) + i % 2, ((i & 3) >> 1) + (2 if i > 7 else 0))


def store(i, cv, **k):
    x, y = place(i)
    was = old[y * T:y * T + T, x * T:x * T + T]
    a = crisp(shrink(cv))
    if k.pop('own', False) is False:
        a = match(a, was, **k)
    a[:2] = a[-2:] = 0 if i not in (4, 5, 7, 14, 6) else a[-2:]
    if i in (4, 5, 7, 14):
        a[:2, :, 3] = 0
    a[:, :2, 3] = a[:, -2:, 3] = 0
    new[y * T:y * T + T, x * T:x * T + T] = bleed(a)
    print('tile', i, 'cover %.2f was %.2f' % ((a[..., 3] > .4).mean(), (was[..., 3] > .4).mean()), flush=True)


todo = set(map(int, sys.argv[4].split(','))) if len(sys.argv) > 4 else set(range(16))
if todo & {1, 13}:
    b, tw = bough()
    store(1, b, contrast=.95)
    store(13, snowed(b, tw), own=True)
if 0 in todo: store(0, spray(OVAL + SMALL, 22, 270, 76, 7, R=.36))
if 15 in todo: store(15, spray(SMALL + OVAL, 26, 260, 62, 8, R=.37))
if 3 in todo: store(3, bloom(), chroma=.2)
if 12 in todo: store(12, spray(SMALL + NARROW, 22, 270, 50, 8, spread=46, R=.36))
if 9 in todo: store(9, spray(BIG, 6, 200, 225, 3, spread=58))
if 11 in todo: store(11, needles())
if 8 in todo: store(8, strands())
if 4 in todo: store(4, grass())
if 5 in todo: store(5, weeds())
if 7 in todo: store(7, ferns())
if 14 in todo: store(14, grain())
out = (np.clip(new, 0, 1) * 255 + .5).astype(np.uint8)
out[..., :3][out[..., 3] == 0] &= 0xf0
with open(OUT, 'wb') as f:
    f.write(gzip.compress(struct.pack('<3I', W, H, 1) + out.tobytes(), 9))
